//! Turkish carriers for [Laravel Rust](https://laravel.com/rust): a carrier registry, public tracking links, tracking
//! number detection, a unified shipment status model and a carrier driver framework. The counterpart of the PHP
//! package `ozkanozcan/laravel-turkiye-kargo`.
//!
//! > A community package, not an official Laravel package, and not affiliated with any carrier. Carrier names are used
//! > only to identify the services. No carrier documentation or WSDL files are included; the types are written from
//! > scratch.
//!
//! The crate has two layers:
//!
//! - The **core** ([`Carrier`], [`tracking_url`], [`detect`], [`ShipmentStatus`], [`CarrierDriver`], [`FakeDriver`],
//!   the request and response types) does not depend on any framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds [`integration`]: the config section, the `shipments` and
//!   `shipment_events` tables and models, [`KargoService`](integration::KargoService), the
//!   [`ShipmentStatusChanged`](integration::ShipmentStatusChanged) event, the scheduled `kargo:track` command, the
//!   [`TrackingNumber`](integration::TrackingNumber) validation rule and the [`KargoServiceProvider`].
//!
//! ```
//! use laravel_turkiye_kargo::{Carrier, detect, tracking_url};
//!
//! assert_eq!(
//!     tracking_url(Carrier::UpsTr, "1z 999 aa1 0123456784").as_deref(),
//!     Some("https://www.ups.com/track?loc=tr_TR&tracknum=1Z999AA10123456784"),
//! );
//! assert_eq!(detect("1Z999AA10123456784")[0].carrier, Carrier::UpsTr);
//! ```

mod carrier;
mod driver;
mod error;
mod fake;
mod request;
mod status;
pub mod tracking;

#[cfg(feature = "laravel")]
pub mod integration;

pub use carrier::{Carrier, DriverStatus, NUMBER_PLACEHOLDER, TrackingPage};
pub use driver::{Capabilities, CarrierDriver};
pub use error::{KargoError, Result};
pub use fake::{FakeCall, FakeDriver};
pub use request::{
    Address, CashOnDelivery, Label, LabelFormat, Parcel, Quote, QuoteRequest, Shipment, ShipmentRequest,
};
pub use status::{ShipmentStatus, Tracking, TrackingEvent};
pub use tracking::{Candidate, detect, normalize, tracking_url};

#[cfg(feature = "laravel")]
pub use integration::{
    KargoConfig, KargoService, KargoServiceProvider, ShipmentEventRecord, ShipmentRecord, ShipmentStatusChanged,
    TrackingNumber,
};
