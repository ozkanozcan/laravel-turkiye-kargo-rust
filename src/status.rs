//! The unified shipment status model.

use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::carrier::Carrier;
use crate::error::KargoError;

/// Where a shipment is, in words every carrier maps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShipmentStatus {
    /// The shipment was created, the carrier has not collected it (Hazırlandı).
    Created,
    /// The carrier took the parcel (Kabul edildi).
    PickedUp,
    /// On the way between branches (Transferde).
    InTransit,
    /// At the delivery branch (Dağıtım şubesinde).
    AtBranch,
    /// With the courier (Dağıtımda).
    OutForDelivery,
    /// Delivered (Teslim edildi).
    Delivered,
    /// A delivery attempt failed (Teslim edilemedi).
    DeliveryFailed,
    /// On its way back to the sender (İade).
    ReturnedToSender,
    /// Cancelled before pickup (İptal).
    Cancelled,
    /// The carrier's status could not be mapped.
    Unknown,
}

impl ShipmentStatus {
    /// Every status, in the order of a shipment's life.
    pub const ALL: [Self; 10] = [
        Self::Created,
        Self::PickedUp,
        Self::InTransit,
        Self::AtBranch,
        Self::OutForDelivery,
        Self::Delivered,
        Self::DeliveryFailed,
        Self::ReturnedToSender,
        Self::Cancelled,
        Self::Unknown,
    ];

    /// The snake_case code, stored in the database and used in events.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::PickedUp => "picked_up",
            Self::InTransit => "in_transit",
            Self::AtBranch => "at_branch",
            Self::OutForDelivery => "out_for_delivery",
            Self::Delivered => "delivered",
            Self::DeliveryFailed => "delivery_failed",
            Self::ReturnedToSender => "returned_to_sender",
            Self::Cancelled => "cancelled",
            Self::Unknown => "unknown",
        }
    }

    /// The English label.
    #[must_use]
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Created => "Created",
            Self::PickedUp => "Picked up",
            Self::InTransit => "In transit",
            Self::AtBranch => "At delivery branch",
            Self::OutForDelivery => "Out for delivery",
            Self::Delivered => "Delivered",
            Self::DeliveryFailed => "Delivery failed",
            Self::ReturnedToSender => "Returned to sender",
            Self::Cancelled => "Cancelled",
            Self::Unknown => "Unknown",
        }
    }

    /// The Turkish label.
    #[must_use]
    pub const fn label_tr(self) -> &'static str {
        match self {
            Self::Created => "Oluşturuldu",
            Self::PickedUp => "Kabul edildi",
            Self::InTransit => "Transferde",
            Self::AtBranch => "Dağıtım şubesinde",
            Self::OutForDelivery => "Dağıtımda",
            Self::Delivered => "Teslim edildi",
            Self::DeliveryFailed => "Teslim edilemedi",
            Self::ReturnedToSender => "İade",
            Self::Cancelled => "İptal edildi",
            Self::Unknown => "Bilinmiyor",
        }
    }

    /// Whether the shipment's journey is over: nothing more is expected from the carrier.
    #[must_use]
    pub const fn is_final(self) -> bool {
        matches!(self, Self::Delivered | Self::ReturnedToSender | Self::Cancelled)
    }
}

impl fmt::Display for ShipmentStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl FromStr for ShipmentStatus {
    type Err = KargoError;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.code() == code)
            .ok_or_else(|| KargoError::UnknownStatus(code.to_owned()))
    }
}

/// One step of a shipment's history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackingEvent {
    /// The unified status.
    pub status: ShipmentStatus,
    /// The carrier's own status text or code, kept for support and mapping fixes.
    pub raw_status: String,
    /// A human readable description, when the carrier gives one.
    pub description: Option<String>,
    /// Where it happened (branch, city), when the carrier gives it.
    pub location: Option<String>,
    /// When it happened.
    pub at: Option<Timestamp>,
}

impl TrackingEvent {
    /// An event with a status and the carrier's raw status text.
    #[must_use]
    pub fn new(status: ShipmentStatus, raw_status: impl Into<String>) -> Self {
        Self {
            status,
            raw_status: raw_status.into(),
            description: None,
            location: None,
            at: None,
        }
    }

    /// Sets the description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());

        self
    }

    /// Sets the location.
    #[must_use]
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());

        self
    }

    /// Sets the time.
    #[must_use]
    pub const fn at(mut self, at: Timestamp) -> Self {
        self.at = Some(at);

        self
    }
}

/// A carrier's answer to a tracking request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tracking {
    /// The carrier that answered.
    pub carrier: Carrier,
    /// The tracking number asked about.
    pub tracking_number: String,
    /// The current status: that of the newest event, or `Unknown` without events.
    pub status: ShipmentStatus,
    /// The history, oldest first. Events without a time keep their position.
    pub events: Vec<TrackingEvent>,
}

impl Tracking {
    /// Builds the answer from events given in any order; events with a time are sorted oldest first (stable), and the
    /// status is that of the last event.
    #[must_use]
    pub fn new(carrier: Carrier, tracking_number: impl Into<String>, mut events: Vec<TrackingEvent>) -> Self {
        if events.iter().all(|event| event.at.is_some()) {
            events.sort_by_key(|event| event.at);
        }

        let status = events.last().map_or(ShipmentStatus::Unknown, |event| event.status);

        Self {
            carrier,
            tracking_number: tracking_number.into(),
            status,
            events,
        }
    }
}
