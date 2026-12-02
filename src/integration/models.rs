use ::laravel::model::model;
use ::laravel::numeric::Decimal;
use ::laravel::time::Timestamp;

use crate::{Carrier, ShipmentStatus};

/// A shipment kept in the `shipments` table, created by the package's migration.
///
/// `status` holds the code of a [`ShipmentStatus`]; read it with [`status_kind`](Self::status_kind). The fields are plain
/// columns, so create and update rows with `create!` and `update!` like any model.
#[model(table = "shipments")]
pub struct ShipmentRecord {
    pub id: i64,
    /// The carrier code, for example `yurtici`.
    pub carrier: String,
    /// Your own reference, such as an order number.
    pub reference: Option<String>,
    /// The carrier's tracking number.
    pub tracking_number: Option<String>,
    /// The code of the unified status.
    #[default]
    pub status: String,
    /// The carrier's own text for the last status.
    pub raw_status: Option<String>,
    /// The cash on delivery amount.
    pub cod_amount: Option<Decimal>,
    /// The cash on delivery currency.
    pub cod_currency: Option<String>,
    pub recipient_name: Option<String>,
    pub recipient_province: Option<String>,
    pub recipient_district: Option<String>,
    /// Volumetric weight in desi.
    pub desi: Option<Decimal>,
    /// Weight in kilograms.
    pub weight_kg: Option<Decimal>,
    #[default]
    pub parcel_count: i32,
    /// When the carrier was last asked.
    pub last_tracked_at: Option<Timestamp>,
    /// When the parcel was delivered.
    pub delivered_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl ShipmentRecord {
    /// The unified status; `Unknown` when the column holds a code this version does not know.
    #[must_use]
    pub fn status_kind(&self) -> ShipmentStatus {
        self.status.parse().unwrap_or(ShipmentStatus::Unknown)
    }

    /// The carrier, when the column holds a code in the registry.
    #[must_use]
    pub fn carrier_kind(&self) -> Option<Carrier> {
        self.carrier.parse().ok()
    }

    /// Whether the carrier is still expected to report news: it has a tracking number and the status is not final.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.tracking_number.is_some() && !self.status_kind().is_final()
    }

    /// The public tracking page for this shipment (see [`crate::tracking_url`]).
    #[must_use]
    pub fn tracking_url(&self) -> Option<String> {
        crate::tracking_url(self.carrier_kind()?, self.tracking_number.as_deref()?)
    }

    /// The cash on delivery amount as a `rust_decimal` value.
    #[must_use]
    pub fn cod(&self) -> Option<rust_decimal::Decimal> {
        self.cod_amount.as_ref()?.to_string().parse().ok()
    }
}

/// One step of a shipment's history, in the `shipment_events` table.
#[model(table = "shipment_events")]
pub struct ShipmentEventRecord {
    pub id: i64,
    pub shipment_id: i64,
    /// The code of the unified status.
    pub status: String,
    /// The carrier's own status text or code.
    pub raw_status: String,
    pub description: Option<String>,
    pub location: Option<String>,
    /// When it happened, according to the carrier.
    pub occurred_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl ShipmentEventRecord {
    /// The unified status; `Unknown` when the column holds a code this version does not know.
    #[must_use]
    pub fn status_kind(&self) -> ShipmentStatus {
        self.status.parse().unwrap_or(ShipmentStatus::Unknown)
    }
}
