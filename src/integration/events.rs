use crate::{Carrier, ShipmentStatus};

/// Dispatched when a refresh moves a shipment to another status.
///
/// ```ignore
/// #[laravel::event::listener]
/// async fn notify(event: laravel::event::Event<ShipmentStatusChanged>) {
///     // event.to == ShipmentStatus::Delivered ...
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipmentStatusChanged {
    /// The id of the `shipments` row.
    pub shipment_id: i64,
    /// The carrier.
    pub carrier: Carrier,
    /// The tracking number.
    pub tracking_number: String,
    /// The status before the refresh.
    pub from: ShipmentStatus,
    /// The status after the refresh.
    pub to: ShipmentStatus,
}
