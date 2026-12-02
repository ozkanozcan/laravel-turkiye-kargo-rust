//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local. The core
//! ([`crate::Carrier`], [`crate::tracking`], [`crate::CarrierDriver`]) never depends on it.

mod commands;
mod config;
mod events;
mod models;
mod provider;
mod rule;
mod service;

pub use commands::track_shipments;
pub use config::{Credentials, KargoConfig};
pub use events::ShipmentStatusChanged;
pub use models::{ShipmentEventRecord, ShipmentRecord};
pub use provider::KargoServiceProvider;
pub use rule::TrackingNumber;
pub use service::{KargoService, RefreshSummary, TrackOutcome};
