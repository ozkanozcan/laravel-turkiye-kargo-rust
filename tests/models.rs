//! The shipment models.
#![cfg(feature = "laravel")]

mod common;

use laravel::model::create;
use laravel_turkiye_kargo::{ShipmentEventRecord, ShipmentRecord, ShipmentStatus};
use rust_decimal::Decimal;

#[tokio::test]
async fn a_shipment_has_defaults_and_helpers() {
    let app = common::app().await;

    app.scope(async || {
        let shipment = create!(ShipmentRecord {
            carrier: "ups_tr",
            tracking_number: "1Z999AA10123456784",
            reference: "ORDER-7",
        })
        .await?;

        assert_eq!(shipment.status, "created");
        assert_eq!(shipment.status_kind(), ShipmentStatus::Created);
        assert_eq!(shipment.parcel_count, 1);
        assert!(shipment.is_active());
        assert_eq!(
            shipment.tracking_url().as_deref(),
            Some("https://www.ups.com/track?loc=tr_TR&tracknum=1Z999AA10123456784")
        );

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_shipment_without_number_or_with_final_status_is_not_active() {
    let app = common::app().await;

    app.scope(async || {
        let none = create!(ShipmentRecord { carrier: "aras" }).await?;
        let delivered = create!(ShipmentRecord {
            carrier: "aras",
            tracking_number: "1234567890",
            status: "delivered",
        })
        .await?;
        let odd = create!(ShipmentRecord {
            carrier: "carrier-from-the-future",
            tracking_number: "1234567890",
            status: "teleported",
        })
        .await?;

        assert!(!none.is_active());
        assert!(!delivered.is_active());
        assert_eq!(odd.status_kind(), ShipmentStatus::Unknown);
        assert_eq!(odd.carrier_kind(), None);
        assert_eq!(odd.tracking_url(), None);
        assert!(odd.is_active());

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn money_and_desi_are_exact() {
    let app = common::app().await;

    app.scope(async || {
        let shipment = create!(ShipmentRecord {
            carrier: "yurtici",
            cod_amount: "129.50".parse::<laravel::numeric::Decimal>().unwrap(),
            cod_currency: "TRY",
            desi: "2.50".parse::<laravel::numeric::Decimal>().unwrap(),
        })
        .await?;
        let loaded = ShipmentRecord::find(shipment.id).await?.expect("the row should exist");

        assert_eq!(loaded.cod(), Some("129.50".parse::<Decimal>().unwrap()));
        assert_eq!(
            loaded.desi.and_then(|desi| desi.to_string().parse::<Decimal>().ok()),
            Some("2.5".parse::<Decimal>().unwrap())
        );

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn deleting_a_shipment_deletes_its_events() {
    let app = common::app().await;

    app.scope(async || {
        let shipment = create!(ShipmentRecord { carrier: "aras" }).await?;

        create!(ShipmentEventRecord {
            shipment_id: shipment.id,
            status: "picked_up",
            raw_status: "KABUL",
        })
        .await?;

        assert_eq!(ShipmentEventRecord::query().count().await?, 1);

        shipment.delete().await?;

        assert_eq!(ShipmentEventRecord::query().count().await?, 0);

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}
