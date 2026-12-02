//! Refreshing shipments through drivers, the status change event and `kargo:track`.
#![cfg(feature = "laravel")]

mod common;

use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_turkiye_kargo::integration::TrackOutcome;
use laravel_turkiye_kargo::{
    Carrier, KargoError, ShipmentEventRecord, ShipmentRecord, ShipmentStatus, ShipmentStatusChanged, TrackingEvent,
};

fn at(text: &str) -> jiff::Timestamp {
    text.parse().expect("the test time should parse")
}

async fn shipment(carrier: &str, number: &str) -> laravel::Result<ShipmentRecord> {
    create!(ShipmentRecord {
        carrier: carrier,
        tracking_number: number,
    })
    .await
}

async fn events(id: i64) -> laravel::Result<Vec<ShipmentEventRecord>> {
    ShipmentEventRecord::query()
        .filter(ShipmentEventRecord::shipment_id.eq(id))
        .order_by(ShipmentEventRecord::id.asc())
        .get()
        .await
}

#[tokio::test]
async fn tracking_stores_events_updates_the_shipment_and_fires_the_event() {
    let (app, driver, service) = common::app_with_driver(Carrier::Yurtici).await;

    driver.script(
        "1234567890",
        vec![
            TrackingEvent::new(ShipmentStatus::PickedUp, "KABUL")
                .description("Kabul edildi")
                .location("Kadıköy")
                .at(at("2026-12-01T08:00:00Z")),
            TrackingEvent::new(ShipmentStatus::Delivered, "TESLIM").at(at("2026-12-02T10:30:00Z")),
        ],
    );

    app.scope(async || {
        let fake = event::fake();
        let mut record = shipment("yurtici", "1234567890").await?;
        let outcome = service.track(&mut record).await?;

        assert_eq!(
            outcome,
            TrackOutcome::Refreshed {
                new_events: 2,
                changed: Some((ShipmentStatus::Created, ShipmentStatus::Delivered)),
            }
        );
        assert_eq!(record.status_kind(), ShipmentStatus::Delivered);
        assert_eq!(record.raw_status.as_deref(), Some("TESLIM"));
        assert_eq!(record.delivered_at, Some(at("2026-12-02T10:30:00Z")));
        assert!(record.last_tracked_at.is_some());
        assert!(!record.is_active());

        let saved = events(record.id).await?;

        assert_eq!(saved.len(), 2);
        assert_eq!(saved[0].status_kind(), ShipmentStatus::PickedUp);
        assert_eq!(saved[0].location.as_deref(), Some("Kadıköy"));
        assert_eq!(saved[0].description.as_deref(), Some("Kabul edildi"));

        fake.assert_dispatched_times::<ShipmentStatusChanged>(1);
        fake.assert_dispatched_where::<ShipmentStatusChanged>(|event| {
            event.shipment_id == record.id
                && event.carrier == Carrier::Yurtici
                && event.tracking_number == "1234567890"
                && event.from == ShipmentStatus::Created
                && event.to == ShipmentStatus::Delivered
        });

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_second_refresh_adds_only_new_events_and_fires_no_event_without_a_change() {
    let (app, driver, service) = common::app_with_driver(Carrier::Aras).await;

    driver.script(
        "1234567890",
        vec![TrackingEvent::new(ShipmentStatus::PickedUp, "KABUL").at(at("2026-12-01T08:00:00Z"))],
    );

    app.scope(async || {
        let fake = event::fake();
        let mut record = shipment("aras", "1234567890").await?;

        service.track(&mut record).await?;

        // Nothing new: same status, same events.
        assert_eq!(
            service.track(&mut record).await?,
            TrackOutcome::Refreshed {
                new_events: 0,
                changed: None
            }
        );
        assert_eq!(events(record.id).await?.len(), 1);

        // A new event with the same status is stored, but the status did not change.
        driver.push_event(
            "1234567890",
            TrackingEvent::new(ShipmentStatus::PickedUp, "KABUL-2").at(at("2026-12-01T09:00:00Z")),
        );

        assert_eq!(
            service.track(&mut record).await?,
            TrackOutcome::Refreshed {
                new_events: 1,
                changed: None
            }
        );
        assert_eq!(events(record.id).await?.len(), 2);

        // A new status fires the event once more.
        driver.push_event(
            "1234567890",
            TrackingEvent::new(ShipmentStatus::InTransit, "T").at(at("2026-12-01T12:00:00Z")),
        );

        service.track(&mut record).await?;

        fake.assert_dispatched_times::<ShipmentStatusChanged>(2);

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_shipment_the_carrier_has_no_events_for_keeps_its_status() {
    let (app, driver, service) = common::app_with_driver(Carrier::Aras).await;

    driver.script("1234567890", vec![]);

    app.scope(async || {
        let mut record = shipment("aras", "1234567890").await?;

        assert_eq!(
            service.track(&mut record).await?,
            TrackOutcome::Refreshed {
                new_events: 0,
                changed: None
            }
        );
        assert_eq!(record.status_kind(), ShipmentStatus::Created);

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_failing_driver_is_an_outcome_and_leaves_the_shipment_alone() {
    let (app, driver, service) = common::app_with_driver(Carrier::Aras).await;

    driver.script(
        "1234567890",
        vec![TrackingEvent::new(ShipmentStatus::PickedUp, "KABUL")],
    );
    driver.fail_next("carrier is down");

    app.scope(async || {
        let fake = event::fake();
        let mut record = shipment("aras", "1234567890").await?;

        assert_eq!(
            service.track(&mut record).await?,
            TrackOutcome::Failed(KargoError::Driver("carrier is down".to_owned()))
        );
        assert_eq!(record.status_kind(), ShipmentStatus::Created);
        assert!(record.last_tracked_at.is_none());

        fake.assert_not_dispatched::<ShipmentStatusChanged>();

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn shipments_that_cannot_be_tracked_are_skipped() {
    let (app, _, service) = common::app_with_driver(Carrier::Aras).await;

    app.scope(async || {
        let mut no_driver = shipment("ptt", "RR123456789TR").await?;
        let mut no_number = create!(ShipmentRecord { carrier: "aras" }).await?;
        let mut unknown = shipment("fedex", "1234567890").await?;

        assert_eq!(
            service.track(&mut no_driver).await?,
            TrackOutcome::Skipped("no driver registered")
        );
        assert_eq!(
            service.track(&mut no_number).await?,
            TrackOutcome::Skipped("no carrier or tracking number")
        );
        assert_eq!(
            service.track(&mut unknown).await?,
            TrackOutcome::Skipped("no carrier or tracking number")
        );

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_driver_that_cannot_track_is_skipped() {
    let app = common::app().await;
    let service = app.resolve::<laravel_turkiye_kargo::KargoService>().await;

    service.extend(
        Carrier::Mng,
        std::sync::Arc::new(
            laravel_turkiye_kargo::FakeDriver::new(Carrier::Mng)
                .with_capabilities(laravel_turkiye_kargo::Capabilities::NONE),
        ),
    );

    app.scope(async || {
        let mut record = shipment("mng", "123456789012").await?;

        assert_eq!(
            service.track(&mut record).await?,
            TrackOutcome::Skipped("the driver cannot track")
        );

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn refresh_active_picks_active_shipments_oldest_first_within_the_limit() {
    let (app, driver, service) = common::app_with_driver(Carrier::Aras).await;

    for number in ["1111111111", "2222222222", "3333333333"] {
        driver.script(number, vec![TrackingEvent::new(ShipmentStatus::InTransit, "T")]);
    }

    app.scope(async || {
        let first = shipment("aras", "1111111111").await?;
        let second = shipment("aras", "2222222222").await?;
        let _third = shipment("aras", "3333333333").await?;
        // Final, other carrier and no number: never refreshed.
        create!(ShipmentRecord {
            carrier: "aras",
            tracking_number: "4444444444",
            status: "delivered"
        })
        .await?;
        shipment("ptt", "RR123456789TR").await?;
        create!(ShipmentRecord { carrier: "aras" }).await?;

        // Limit 2, carrier filter: the two oldest never-tracked shipments of aras.
        let summary = service.refresh_active(2, Some(Carrier::Aras)).await?;

        assert_eq!(
            (summary.refreshed, summary.changed, summary.skipped, summary.failed),
            (2, 2, 0, 0)
        );
        assert_eq!(driver.track_calls("1111111111"), 1);
        assert_eq!(driver.track_calls("2222222222"), 1);
        assert_eq!(driver.track_calls("3333333333"), 0);

        // The ones tracked longest ago (never) go first, so the next run takes the third, then the others.
        let next = service.refresh_active(1, Some(Carrier::Aras)).await?;

        assert_eq!(next.refreshed, 1);
        assert_eq!(driver.track_calls("3333333333"), 1);
        assert_eq!(
            ShipmentRecord::find(first.id).await?.unwrap().status_kind(),
            ShipmentStatus::InTransit
        );
        assert_eq!(
            ShipmentRecord::find(second.id).await?.unwrap().status_kind(),
            ShipmentStatus::InTransit
        );

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn kargo_track_refreshes_active_shipments() {
    let (app, driver, _) = common::app_with_driver(Carrier::Yurtici).await;

    driver.script(
        "1234567890",
        vec![TrackingEvent::new(ShipmentStatus::OutForDelivery, "DAGITIM")],
    );
    driver.script(
        "0987654321",
        vec![TrackingEvent::new(ShipmentStatus::Delivered, "TESLIM")],
    );

    app.scope(async || {
        shipment("yurtici", "1234567890").await?;
        shipment("yurtici", "0987654321").await?;
        shipment("ptt", "RR123456789TR").await?;

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();

    app.command("kargo:track")
        .await
        .assert_successful()
        .assert_error_output_contains("Refreshed 2 shipment(s), 2 changed status. Skipped: 1. Failed: 0.");

    app.assert_database_has(
        "shipments",
        serde_json::json!({ "tracking_number": "1234567890", "status": "out_for_delivery" }),
    )
    .await;
    app.assert_database_has(
        "shipments",
        serde_json::json!({ "tracking_number": "0987654321", "status": "delivered" }),
    )
    .await;

    // Delivered shipments are final and left alone.
    app.command("kargo:track")
        .await
        .assert_successful()
        .assert_error_output_contains("Refreshed 1 shipment(s), 0 changed status. Skipped: 1. Failed: 0.");
}

#[tokio::test]
async fn kargo_track_honours_limit_and_carrier() {
    let (app, driver, _) = common::app_with_driver(Carrier::Aras).await;

    for number in ["1111111111", "2222222222"] {
        driver.script(number, vec![TrackingEvent::new(ShipmentStatus::InTransit, "T")]);
    }

    app.scope(async || {
        shipment("aras", "1111111111").await?;
        shipment("aras", "2222222222").await?;

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();

    app.command("kargo:track --limit=1 --carrier=aras")
        .await
        .assert_successful()
        .assert_error_output_contains("Refreshed 1 shipment(s)");

    app.command("kargo:track --carrier=fedex")
        .await
        .assert_failed()
        .assert_error_output_contains("Unknown carrier [fedex].");
}

#[tokio::test]
async fn kargo_track_counts_failures() {
    let (app, driver, _) = common::app_with_driver(Carrier::Aras).await;

    driver.fail_next("carrier is down");

    app.scope(async || {
        shipment("aras", "1111111111").await?;

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();

    app.command("kargo:track")
        .await
        .assert_successful()
        .assert_error_output_contains("Refreshed 0 shipment(s), 0 changed status. Skipped: 0. Failed: 1.");
}
