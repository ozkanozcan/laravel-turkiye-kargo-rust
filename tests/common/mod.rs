#![allow(dead_code)]

use std::sync::Arc;

use laravel::Application;
use laravel::config::database::ConnectionConfig;
use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_turkiye_kargo::{Carrier, FakeDriver, KargoService, KargoServiceProvider};

/// A test application with the provider and an in-memory SQLite database.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(KargoServiceProvider);
        })
        .with_config(|config, _| {
            let mut connection = ConnectionConfig::new("sqlite::memory:");
            connection.max_connections = 1;
            config.database.default = "app".into();
            config.database.add_connection("app", connection);
        })
}

/// The application with the package's migrations run.
pub async fn migrated(app: Application) -> Application {
    app.command("migrate").await.assert_successful();

    app
}

pub async fn app() -> Application {
    migrated(configure().create()).await
}

/// A migrated application whose service has a fake driver for `carrier`.
pub async fn app_with_driver(carrier: Carrier) -> (Application, Arc<FakeDriver>, Inject<KargoService>) {
    let app = app().await;
    let driver = Arc::new(FakeDriver::new(carrier));
    let service = app.resolve::<KargoService>().await;

    service.extend(carrier, driver.clone());

    (app, driver, service)
}
