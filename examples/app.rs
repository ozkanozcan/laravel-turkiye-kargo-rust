//! Shipments, the fake driver and a status change in a tiny application with an in-memory SQLite database.
//!
//! ```shell
//! cargo run --example app
//! ```
//!
//! In a real application you register `KargoServiceProvider` in `src/app.rs`, run `laravel migrate` and register your
//! drivers on the `KargoService` at boot.

use std::sync::Arc;

use laravel::Application;
use laravel::config::database::ConnectionConfig;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_turkiye_kargo::{
    Carrier, FakeDriver, KargoService, KargoServiceProvider, ShipmentRecord, ShipmentStatus, TrackingEvent,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(KargoServiceProvider);
        })
        .with_config(|config, _| {
            let mut connection = ConnectionConfig::new("sqlite::memory:");
            connection.max_connections = 1;
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
        .create();

    // `laravel migrate` in a real application.
    app.command("migrate --force").await.assert_successful();

    let driver = Arc::new(FakeDriver::new(Carrier::Yurtici));
    let service = app.resolve::<KargoService>().await;

    service.extend(Carrier::Yurtici, driver.clone());
    driver.script(
        "1234567890",
        vec![
            TrackingEvent::new(ShipmentStatus::PickedUp, "KABUL"),
            TrackingEvent::new(ShipmentStatus::OutForDelivery, "DAGITIMDA"),
        ],
    );

    app.scope(async || {
        let mut shipment = create!(ShipmentRecord {
            carrier: "yurtici",
            tracking_number: "1234567890",
            reference: "ORDER-1001",
        })
        .await?;

        println!("track at {:?}", shipment.tracking_url());

        let outcome = service.track(&mut shipment).await?;

        println!("{outcome:?}");
        println!("status is now {}", shipment.status_kind().label_tr());

        Ok(())
    })
    .await
}
