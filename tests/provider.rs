//! The service provider: config section, migrations, singleton, command and schedule.
#![cfg(feature = "laravel")]

mod common;

use laravel::testing::prelude::*;
use laravel_turkiye_kargo::{Carrier, KargoConfig, KargoService};

#[tokio::test]
async fn the_config_section_has_defaults() {
    let app = common::configure().create();
    let config = app.config().section::<KargoConfig>();

    assert_eq!(config.default_carrier, "yurtici");
    assert_eq!(config.default_carrier(), Some(Carrier::Yurtici));
    assert!(config.schedule_enabled);
    assert_eq!(config.track_cron, "*/15 * * * *");
    assert_eq!(config.track_limit, 200);

    for carrier in Carrier::ALL {
        assert!(!config.credentials(carrier).is_complete());
    }
}

#[tokio::test]
async fn the_config_section_reads_the_environment_and_hides_secrets() {
    let app = common::configure()
        .with_envs([
            ("KARGO_DEFAULT_CARRIER", "aras"),
            ("KARGO_SCHEDULE_ENABLED", "false"),
            ("KARGO_TRACK_CRON", "0 * * * *"),
            ("KARGO_TRACK_LIMIT", "10"),
            ("KARGO_ARAS_USERNAME", "shop-user"),
            ("KARGO_ARAS_PASSWORD", "s3cret-value"),
            ("KARGO_TRENDYOL_EXPRESS_USERNAME", "ty"),
        ])
        .create();
    let config = app.config().section::<KargoConfig>();

    assert_eq!(config.default_carrier(), Some(Carrier::Aras));
    assert!(!config.schedule_enabled);
    assert_eq!(config.track_cron, "0 * * * *");
    assert_eq!(config.track_limit, 10);

    let aras = config.credentials(Carrier::Aras);

    assert_eq!(aras.username, Some("shop-user"));
    assert_eq!(aras.password, Some("s3cret-value"));
    assert!(aras.is_complete());
    assert_eq!(config.credentials(Carrier::TrendyolExpress).username, Some("ty"));
    assert!(!config.credentials(Carrier::TrendyolExpress).is_complete());

    let debug = format!("{config:?} {aras:?}");

    assert!(!debug.contains("s3cret-value"));
    assert!(!debug.contains("shop-user"));
    assert!(debug.contains("[redacted]"));
}

#[tokio::test]
async fn an_unknown_default_carrier_is_none() {
    let app = common::configure().with_env("KARGO_DEFAULT_CARRIER", "fedex").create();

    assert_eq!(app.config().section::<KargoConfig>().default_carrier(), None);
}

#[tokio::test]
async fn the_service_is_a_singleton_that_holds_drivers() {
    let app = common::configure().create();
    let first = app.resolve::<KargoService>().await;
    let second = app.resolve::<KargoService>().await;

    assert!(std::ptr::eq(&*first, &*second));
    assert!(first.carriers().is_empty());
    assert!(first.default_driver().is_none());

    let (_, _, service) = common::app_with_driver(Carrier::Yurtici).await;

    assert_eq!(service.carriers(), [Carrier::Yurtici]);
    assert!(service.default_driver().is_some());
    assert!(service.driver(Carrier::Aras).is_none());
    assert!(format!("{service:?}").contains("Yurtici"));
}

#[tokio::test]
async fn migrating_creates_both_tables() {
    let app = common::app().await;

    app.assert_database_count("shipments", 0).await;
    app.assert_database_count("shipment_events", 0).await;
}

#[tokio::test]
async fn kargo_track_is_scheduled_unless_disabled() {
    let app = common::app().await;

    app.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_contains("kargo:track");

    let off = common::configure().with_env("KARGO_SCHEDULE_ENABLED", "false").create();

    off.command("schedule:list")
        .await
        .assert_successful()
        .assert_output_missing("kargo:track");
}
