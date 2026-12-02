//! An in-memory driver for tests and for applications that want to run without a carrier.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use async_trait::async_trait;
use rust_decimal::Decimal;

use crate::carrier::Carrier;
use crate::driver::{Capabilities, CarrierDriver};
use crate::error::{KargoError, Result};
use crate::request::{Label, LabelFormat, Quote, QuoteRequest, Shipment, ShipmentRequest};
use crate::status::{ShipmentStatus, Tracking, TrackingEvent};

/// A call a [`FakeDriver`] received, for assertions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeCall {
    /// `create_shipment`, with the request's reference.
    CreateShipment(Option<String>),
    /// `label`, with the tracking number.
    Label(String),
    /// `track`, with the tracking number.
    Track(String),
    /// `cancel`, with the tracking number.
    Cancel(String),
    /// `quote`.
    Quote,
}

#[derive(Debug, Default)]
struct State {
    next_number: u64,
    events: HashMap<String, Vec<TrackingEvent>>,
    references: HashMap<String, Option<String>>,
    quotes: Option<Vec<Quote>>,
    failure: Option<String>,
    calls: Vec<FakeCall>,
}

/// A driver that keeps shipments in memory. It supports every capability unless [`with_capabilities`] says otherwise.
///
/// Tracking histories are scripted with [`script`](Self::script) and [`push_event`](Self::push_event); shipments it
/// creates get numbers `FAKE0000000001`, `FAKE0000000002` and so on, and start with a `Created` event.
///
/// [`with_capabilities`]: Self::with_capabilities
#[derive(Debug)]
pub struct FakeDriver {
    carrier: Carrier,
    capabilities: Capabilities,
    state: Mutex<State>,
}

impl FakeDriver {
    /// A fake driver that stands in for `carrier`.
    #[must_use]
    pub fn new(carrier: Carrier) -> Self {
        Self {
            carrier,
            capabilities: Capabilities::ALL,
            state: Mutex::new(State::default()),
        }
    }

    /// Restricts the capabilities. A method the driver no longer supports answers `Unsupported`.
    #[must_use]
    pub const fn with_capabilities(mut self, capabilities: Capabilities) -> Self {
        self.capabilities = capabilities;

        self
    }

    /// Sets what `quote` returns instead of the default single quote of 50.00 TRY.
    #[must_use]
    pub fn with_quotes(self, quotes: Vec<Quote>) -> Self {
        self.lock().quotes = Some(quotes);

        self
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Replaces the history of a tracking number.
    pub fn script(&self, tracking_number: &str, events: Vec<TrackingEvent>) {
        self.lock().events.insert(tracking_number.to_owned(), events);
    }

    /// Appends an event to a tracking number's history.
    pub fn push_event(&self, tracking_number: &str, event: TrackingEvent) {
        self.lock()
            .events
            .entry(tracking_number.to_owned())
            .or_default()
            .push(event);
    }

    /// Makes the next call fail once with [`KargoError::Driver`].
    pub fn fail_next(&self, message: impl Into<String>) {
        self.lock().failure = Some(message.into());
    }

    /// The calls received so far, oldest first.
    #[must_use]
    pub fn calls(&self) -> Vec<FakeCall> {
        self.lock().calls.clone()
    }

    /// How many times `track` was called for this number.
    #[must_use]
    pub fn track_calls(&self, tracking_number: &str) -> usize {
        self.lock()
            .calls
            .iter()
            .filter(|call| matches!(call, FakeCall::Track(number) if number == tracking_number))
            .count()
    }

    fn begin(&self, capability: &'static str, supported: bool, call: FakeCall) -> Result<MutexGuard<'_, State>> {
        if !supported {
            return Err(self.unsupported(capability));
        }

        let mut state = self.lock();

        state.calls.push(call);

        match state.failure.take() {
            Some(message) => Err(KargoError::Driver(message)),
            None => Ok(state),
        }
    }
}

#[async_trait]
impl CarrierDriver for FakeDriver {
    fn carrier(&self) -> Carrier {
        self.carrier
    }

    fn capabilities(&self) -> Capabilities {
        self.capabilities
    }

    async fn create_shipment(&self, request: &ShipmentRequest) -> Result<Shipment> {
        let mut state = self.begin(
            "create_shipment",
            self.capabilities.create_shipment,
            FakeCall::CreateShipment(request.reference.clone()),
        )?;

        request.validate()?;

        state.next_number += 1;

        let tracking_number = format!("FAKE{:010}", state.next_number);

        state.events.insert(
            tracking_number.clone(),
            vec![TrackingEvent::new(ShipmentStatus::Created, "CREATED")],
        );
        state
            .references
            .insert(tracking_number.clone(), request.reference.clone());

        Ok(Shipment {
            carrier: self.carrier,
            tracking_number,
            reference: request.reference.clone(),
            status: ShipmentStatus::Created,
        })
    }

    async fn label(&self, tracking_number: &str) -> Result<Label> {
        let state = self.begin(
            "label",
            self.capabilities.label,
            FakeCall::Label(tracking_number.to_owned()),
        )?;

        if !state.events.contains_key(tracking_number) {
            return Err(KargoError::NotFound(tracking_number.to_owned()));
        }

        Ok(Label {
            format: LabelFormat::Pdf,
            content: b"%PDF-1.4 fake label".to_vec(),
        })
    }

    async fn track(&self, tracking_number: &str) -> Result<Tracking> {
        let state = self.begin(
            "track",
            self.capabilities.track,
            FakeCall::Track(tracking_number.to_owned()),
        )?;

        let events = state
            .events
            .get(tracking_number)
            .ok_or_else(|| KargoError::NotFound(tracking_number.to_owned()))?;

        Ok(Tracking::new(self.carrier, tracking_number, events.clone()))
    }

    async fn cancel(&self, tracking_number: &str) -> Result<()> {
        let mut state = self.begin(
            "cancel",
            self.capabilities.cancel,
            FakeCall::Cancel(tracking_number.to_owned()),
        )?;

        let events = state
            .events
            .get_mut(tracking_number)
            .ok_or_else(|| KargoError::NotFound(tracking_number.to_owned()))?;

        let status = events.last().map_or(ShipmentStatus::Unknown, |event| event.status);

        if status != ShipmentStatus::Created {
            return Err(KargoError::InvalidRequest(
                "Only a shipment that was not collected can be cancelled.".to_owned(),
            ));
        }

        events.push(TrackingEvent::new(ShipmentStatus::Cancelled, "CANCELLED"));

        Ok(())
    }

    async fn quote(&self, request: &QuoteRequest) -> Result<Vec<Quote>> {
        let state = self.begin("quote", self.capabilities.quote, FakeCall::Quote)?;

        request.validate()?;

        Ok(state.quotes.clone().unwrap_or_else(|| {
            vec![Quote {
                carrier: self.carrier,
                amount: Decimal::new(5000, 2),
                currency: "TRY".to_owned(),
                estimated_days: Some(2),
            }]
        }))
    }
}
