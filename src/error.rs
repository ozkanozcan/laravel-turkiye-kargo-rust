//! Typed errors of the core.

use crate::carrier::Carrier;

/// Result type used across the crate.
pub type Result<T, E = KargoError> = std::result::Result<T, E>;

/// Why a carrier operation or a request check failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KargoError {
    /// The carrier code is not in the registry.
    #[error("Unknown carrier [{0}].")]
    UnknownCarrier(String),
    /// The shipment status text is not one of the unified statuses.
    #[error("Unknown shipment status [{0}].")]
    UnknownStatus(String),
    /// The tracking number cannot be a tracking number.
    #[error("Invalid tracking number: {0}")]
    InvalidTrackingNumber(&'static str),
    /// A request failed its own checks before it reached a driver.
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    /// The driver does not offer this capability.
    #[error("The {carrier} driver does not support {capability}.", carrier = .carrier.code())]
    Unsupported {
        /// The carrier whose driver was asked.
        carrier: Carrier,
        /// The capability: `create_shipment`, `label`, `track`, `cancel` or `quote`.
        capability: &'static str,
    },
    /// The carrier does not know this shipment.
    #[error("Shipment [{0}] was not found.")]
    NotFound(String),
    /// A driver failed. Drivers must keep credentials out of the message.
    #[error("Carrier driver error: {0}")]
    Driver(String),
}
