use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::KargoConfig;
use crate::integration::service::KargoService;

/// Registers the `kargo` config section, the package's migrations, the [`KargoService`] singleton, the `kargo:track`
/// command and its schedule.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_turkiye_kargo::KargoServiceProvider);
/// })
/// ```
///
/// Then run `laravel migrate` to create the `shipments` and `shipment_events` tables. The scheduler needs the usual
/// `schedule:run` cron entry; set `KARGO_SCHEDULE_ENABLED=false` to schedule `kargo:track` yourself.
#[derive(Debug, Clone, Copy, Default)]
pub struct KargoServiceProvider;

::laravel::db::migrations!(fn migrations = "database/migrations");

impl ServiceProvider for KargoServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<KargoConfig>().clone();

        app.migrations().add(migrations());

        app.singleton(async |app| Ok(KargoService::new(app.config().section::<KargoConfig>().clone())));

        if config.schedule_enabled {
            app.schedule()
                .command("kargo:track")
                .name("kargo:track")
                .cron(&config.track_cron)
                .without_overlapping();
        }

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
