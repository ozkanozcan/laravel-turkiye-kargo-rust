//! The carrier driver trait.

use async_trait::async_trait;

use crate::carrier::Carrier;
use crate::error::{KargoError, Result};
use crate::request::{Label, Quote, QuoteRequest, Shipment, ShipmentRequest};
use crate::status::Tracking;

/// What a driver can do. Every capability is optional.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Capabilities {
    /// [`CarrierDriver::create_shipment`].
    pub create_shipment: bool,
    /// [`CarrierDriver::label`].
    pub label: bool,
    /// [`CarrierDriver::track`].
    pub track: bool,
    /// [`CarrierDriver::cancel`].
    pub cancel: bool,
    /// [`CarrierDriver::quote`].
    pub quote: bool,
}

impl Capabilities {
    /// No capability.
    pub const NONE: Self = Self {
        create_shipment: false,
        label: false,
        track: false,
        cancel: false,
        quote: false,
    };

    /// Every capability.
    pub const ALL: Self = Self {
        create_shipment: true,
        label: true,
        track: true,
        cancel: true,
        quote: true,
    };
}

/// A carrier's API. A driver overrides the methods it supports and reports them in [`capabilities`](Self::capabilities);
/// the others answer [`KargoError::Unsupported`].
///
/// Drivers must never put credentials in an error message or a `Debug` output.
#[async_trait]
pub trait CarrierDriver: Send + Sync {
    /// The carrier this driver talks to.
    fn carrier(&self) -> Carrier;

    /// What the driver supports.
    fn capabilities(&self) -> Capabilities;

    /// Creates a shipment.
    ///
    /// # Errors
    ///
    /// [`KargoError::Unsupported`] by default.
    async fn create_shipment(&self, _request: &ShipmentRequest) -> Result<Shipment> {
        Err(self.unsupported("create_shipment"))
    }

    /// Fetches the shipping label.
    ///
    /// # Errors
    ///
    /// [`KargoError::Unsupported`] by default.
    async fn label(&self, _tracking_number: &str) -> Result<Label> {
        Err(self.unsupported("label"))
    }

    /// Fetches the tracking history.
    ///
    /// # Errors
    ///
    /// [`KargoError::Unsupported`] by default.
    async fn track(&self, _tracking_number: &str) -> Result<Tracking> {
        Err(self.unsupported("track"))
    }

    /// Cancels a shipment that was not collected yet.
    ///
    /// # Errors
    ///
    /// [`KargoError::Unsupported`] by default.
    async fn cancel(&self, _tracking_number: &str) -> Result<()> {
        Err(self.unsupported("cancel"))
    }

    /// Prices a shipment. A carrier may offer several services, hence a list.
    ///
    /// # Errors
    ///
    /// [`KargoError::Unsupported`] by default.
    async fn quote(&self, _request: &QuoteRequest) -> Result<Vec<Quote>> {
        Err(self.unsupported("quote"))
    }

    /// The error for a capability the driver does not have.
    fn unsupported(&self, capability: &'static str) -> KargoError {
        KargoError::Unsupported {
            carrier: self.carrier(),
            capability,
        }
    }
}
