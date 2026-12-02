use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use ::laravel::model::{create, update};
use ::laravel::time::Timestamp;

use crate::integration::config::KargoConfig;
use crate::integration::events::ShipmentStatusChanged;
use crate::integration::models::{ShipmentEventRecord, ShipmentRecord};
use crate::{Carrier, CarrierDriver, KargoError, ShipmentStatus};

/// What a refresh of one shipment did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackOutcome {
    /// The carrier answered. `new_events` events were stored; `changed` is the status change, if any (the
    /// [`ShipmentStatusChanged`](crate::ShipmentStatusChanged) event was dispatched for it).
    Refreshed {
        /// How many history events were new.
        new_events: usize,
        /// The old and new status, when they differ.
        changed: Option<(ShipmentStatus, ShipmentStatus)>,
    },
    /// Nothing was asked: no tracking number, an unknown carrier code, no driver registered for the carrier, or a
    /// driver that cannot track.
    Skipped(&'static str),
    /// The driver failed. The shipment is untouched.
    Failed(KargoError),
}

/// The result of [`KargoService::refresh_active`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefreshSummary {
    /// Shipments the carrier was asked about successfully.
    pub refreshed: usize,
    /// Of those, how many changed status.
    pub changed: usize,
    /// Shipments skipped (see [`TrackOutcome::Skipped`]).
    pub skipped: usize,
    /// Shipments whose driver failed.
    pub failed: usize,
}

/// Holds the carrier drivers and refreshes shipments through them. Resolve it from the container; the provider
/// registers one without drivers, so register yours (`service.extend(carrier, driver)`) at boot.
///
/// ```ignore
/// let service = laravel::resolve::<KargoService>().await?;
/// service.extend(Carrier::Yurtici, Arc::new(FakeDriver::new(Carrier::Yurtici)));
/// ```
pub struct KargoService {
    config: KargoConfig,
    drivers: RwLock<HashMap<Carrier, Arc<dyn CarrierDriver>>>,
}

impl std::fmt::Debug for KargoService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("KargoService")
            .field("config", &self.config)
            .field("drivers", &self.carriers())
            .finish()
    }
}

impl KargoService {
    /// A service without drivers.
    #[must_use]
    pub fn new(config: KargoConfig) -> Self {
        Self {
            config,
            drivers: RwLock::new(HashMap::new()),
        }
    }

    /// The configuration in use.
    #[must_use]
    pub const fn config(&self) -> &KargoConfig {
        &self.config
    }

    /// Registers the driver for a carrier, replacing an earlier one.
    pub fn extend(&self, carrier: Carrier, driver: Arc<dyn CarrierDriver>) {
        self.drivers
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(carrier, driver);
    }

    /// The driver for a carrier.
    #[must_use]
    pub fn driver(&self, carrier: Carrier) -> Option<Arc<dyn CarrierDriver>> {
        self.drivers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&carrier)
            .cloned()
    }

    /// The driver of the default carrier (`KARGO_DEFAULT_CARRIER`).
    #[must_use]
    pub fn default_driver(&self) -> Option<Arc<dyn CarrierDriver>> {
        self.driver(self.config.default_carrier()?)
    }

    /// The carriers that have a driver, in registry order.
    #[must_use]
    pub fn carriers(&self) -> Vec<Carrier> {
        let drivers = self.drivers.read().unwrap_or_else(std::sync::PoisonError::into_inner);

        Carrier::ALL
            .into_iter()
            .filter(|carrier| drivers.contains_key(carrier))
            .collect()
    }

    /// Asks the carrier about one shipment, stores the events it has not seen and updates the shipment. Dispatches
    /// [`ShipmentStatusChanged`] when the status changed.
    ///
    /// A driver failure is an outcome, not an error; only database and event errors are returned.
    ///
    /// # Errors
    ///
    /// A database or event listener error.
    pub async fn track(&self, shipment: &mut ShipmentRecord) -> ::laravel::Result<TrackOutcome> {
        let (Some(carrier), Some(number)) = (shipment.carrier_kind(), shipment.tracking_number.clone()) else {
            return Ok(TrackOutcome::Skipped("no carrier or tracking number"));
        };
        let Some(driver) = self.driver(carrier) else {
            return Ok(TrackOutcome::Skipped("no driver registered"));
        };

        if !driver.capabilities().track {
            return Ok(TrackOutcome::Skipped("the driver cannot track"));
        }

        let tracking = match driver.track(&number).await {
            Ok(tracking) => tracking,
            Err(error) => return Ok(TrackOutcome::Failed(error)),
        };

        let known: Vec<(String, Option<Timestamp>, Option<String>)> = ShipmentEventRecord::query()
            .filter(ShipmentEventRecord::shipment_id.eq(shipment.id))
            .get()
            .await?
            .into_iter()
            .map(|event| (event.raw_status, event.occurred_at, event.description))
            .collect();
        let mut new_events = 0_usize;

        for event in &tracking.events {
            let key = (event.raw_status.clone(), event.at, event.description.clone());

            if known.contains(&key) {
                continue;
            }

            create!(ShipmentEventRecord {
                shipment_id: shipment.id,
                status: event.status.code(),
                raw_status: event.raw_status.clone(),
                description: event.description.clone(),
                location: event.location.clone(),
                occurred_at: event.at,
            })
            .await?;
            new_events += 1;
        }

        let from = shipment.status_kind();
        let to = if tracking.events.is_empty() {
            from
        } else {
            tracking.status
        };
        let raw_status = tracking.events.last().map(|event| event.raw_status.clone());
        let delivered_at = (to == ShipmentStatus::Delivered && shipment.delivered_at.is_none()).then(|| {
            tracking
                .events
                .last()
                .and_then(|event| event.at)
                .unwrap_or_else(now_timestamp)
        });

        update!(shipment {
            status: to.code(),
            raw_status: raw_status.or_else(|| shipment.raw_status.clone()),
            last_tracked_at: now_timestamp(),
            delivered_at: delivered_at.or(shipment.delivered_at),
        })
        .await?;

        let changed = (from != to).then_some((from, to));

        if let Some((from, to)) = changed {
            ::laravel::event::dispatch(ShipmentStatusChanged {
                shipment_id: shipment.id,
                carrier,
                tracking_number: number,
                from,
                to,
            })
            .await?;
        }

        Ok(TrackOutcome::Refreshed { new_events, changed })
    }

    /// Refreshes active shipments (a tracking number and a status that is not final), the ones tracked longest ago
    /// first, at most `limit`, optionally of one carrier only.
    ///
    /// # Errors
    ///
    /// A database or event listener error.
    pub async fn refresh_active(&self, limit: u64, carrier: Option<Carrier>) -> ::laravel::Result<RefreshSummary> {
        let finals: Vec<&str> = ShipmentStatus::ALL
            .into_iter()
            .filter(|status| status.is_final())
            .map(ShipmentStatus::code)
            .collect();
        let mut query = ShipmentRecord::query()
            .filter(!ShipmentRecord::tracking_number.is_null())
            .filter(!ShipmentRecord::status.is_in(finals));

        if let Some(carrier) = carrier {
            query = query.filter(ShipmentRecord::carrier.eq(carrier.code()));
        }

        let shipments = query
            .order_by(ShipmentRecord::last_tracked_at.asc())
            .order_by(ShipmentRecord::id.asc())
            .limit(limit)
            .get()
            .await?;
        let mut summary = RefreshSummary::default();

        for mut shipment in shipments {
            match self.track(&mut shipment).await? {
                TrackOutcome::Refreshed { changed, .. } => {
                    summary.refreshed += 1;
                    summary.changed += usize::from(changed.is_some());
                }
                TrackOutcome::Skipped(_) => summary.skipped += 1,
                TrackOutcome::Failed(error) => {
                    summary.failed += 1;
                    tracing_warn(&shipment, &error);
                }
            }
        }

        Ok(summary)
    }
}

fn now_timestamp() -> Timestamp {
    ::laravel::now().timestamp()
}

fn tracing_warn(shipment: &ShipmentRecord, error: &KargoError) {
    tracing::warn!(shipment_id = shipment.id, %error, "kargo: the carrier driver failed");
}
