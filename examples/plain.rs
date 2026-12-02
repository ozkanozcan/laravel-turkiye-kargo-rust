//! The core without the framework: tracking links, detection and the fake driver.
//!
//! ```shell
//! cargo run --example plain --no-default-features
//! ```

use laravel_turkiye_kargo::{
    Address, Carrier, CarrierDriver, FakeDriver, Parcel, ShipmentRequest, detect, tracking_url,
};
use rust_decimal::Decimal;

#[tokio::main(flavor = "current_thread")]
async fn main() -> laravel_turkiye_kargo::Result<()> {
    let number = "1Z 999 AA1 0123456784";

    for candidate in detect(number) {
        println!("{} ({}%)", candidate.carrier.name(), candidate.confidence);
    }

    println!("{:?}", tracking_url(Carrier::UpsTr, number));

    let driver = FakeDriver::new(Carrier::Yurtici);
    let request = ShipmentRequest::new(
        Address::new("Shop", "İstanbul", "Kadıköy", "Moda Cad. 1"),
        Address::new("Ayşe Yılmaz", "Ankara", "Çankaya", "Atatürk Blv. 2"),
        vec![Parcel::desi(Decimal::new(25, 1))],
    )
    .cash_on_delivery(Decimal::new(12950, 2))
    .reference("ORDER-1001");
    let shipment = driver.create_shipment(&request).await?;
    let tracking = driver.track(&shipment.tracking_number).await?;

    println!("{} is {}", shipment.tracking_number, tracking.status.label_en());

    Ok(())
}
