use std::fmt;

use ::laravel::config::Section;

use crate::Carrier;

/// The credentials of one carrier. Read from the environment but not used by any driver in 0.1.0: they are
/// placeholders for the drivers that come with carrier documentation. `Debug` never shows a value.
#[derive(Clone, Copy)]
pub struct Credentials<'a> {
    /// The account or API user name.
    pub username: Option<&'a str>,
    /// The password or API secret.
    pub password: Option<&'a str>,
}

impl Credentials<'_> {
    /// Whether both values are set.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        self.username.is_some() && self.password.is_some()
    }
}

impl fmt::Debug for Credentials<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Credentials")
            .field("username", &self.username.map(|_| "[redacted]"))
            .field("password", &self.password.map(|_| "[redacted]"))
            .finish()
    }
}

/// The `kargo` configuration section, read from the environment. The PHP package's `config/kargo.php` uses the same
/// variable names.
///
/// The carrier credentials (`KARGO_<CODE>_USERNAME` and `KARGO_<CODE>_PASSWORD`) are placeholders in 0.1.0: no
/// carrier driver exists yet, so nothing reads them. They never appear in `Debug` output.
#[derive(Clone, Section)]
pub struct KargoConfig {
    /// The carrier code used when a call does not name one.
    #[env("KARGO_DEFAULT_CARRIER", default = "yurtici")]
    pub default_carrier: String,
    /// Register the scheduled `kargo:track` task.
    #[env("KARGO_SCHEDULE_ENABLED", default = true)]
    pub schedule_enabled: bool,
    /// The cron expression of the `kargo:track` task.
    #[env("KARGO_TRACK_CRON", default = "*/15 * * * *")]
    pub track_cron: String,
    /// The most shipments one `kargo:track` run refreshes.
    #[env("KARGO_TRACK_LIMIT", default = 200)]
    pub track_limit: u64,
    /// yurtici API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_YURTICI_USERNAME")]
    yurtici_username: Option<String>,
    /// yurtici API password (placeholder, unused in 0.1.0).
    #[env("KARGO_YURTICI_PASSWORD")]
    yurtici_password: Option<String>,
    /// aras API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_ARAS_USERNAME")]
    aras_username: Option<String>,
    /// aras API password (placeholder, unused in 0.1.0).
    #[env("KARGO_ARAS_PASSWORD")]
    aras_password: Option<String>,
    /// mng API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_MNG_USERNAME")]
    mng_username: Option<String>,
    /// mng API password (placeholder, unused in 0.1.0).
    #[env("KARGO_MNG_PASSWORD")]
    mng_password: Option<String>,
    /// ptt API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_PTT_USERNAME")]
    ptt_username: Option<String>,
    /// ptt API password (placeholder, unused in 0.1.0).
    #[env("KARGO_PTT_PASSWORD")]
    ptt_password: Option<String>,
    /// surat API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_SURAT_USERNAME")]
    surat_username: Option<String>,
    /// surat API password (placeholder, unused in 0.1.0).
    #[env("KARGO_SURAT_PASSWORD")]
    surat_password: Option<String>,
    /// ups_tr API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_UPS_TR_USERNAME")]
    ups_tr_username: Option<String>,
    /// ups_tr API password (placeholder, unused in 0.1.0).
    #[env("KARGO_UPS_TR_PASSWORD")]
    ups_tr_password: Option<String>,
    /// hepsijet API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_HEPSIJET_USERNAME")]
    hepsijet_username: Option<String>,
    /// hepsijet API password (placeholder, unused in 0.1.0).
    #[env("KARGO_HEPSIJET_PASSWORD")]
    hepsijet_password: Option<String>,
    /// kolaygelsin API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_KOLAYGELSIN_USERNAME")]
    kolaygelsin_username: Option<String>,
    /// kolaygelsin API password (placeholder, unused in 0.1.0).
    #[env("KARGO_KOLAYGELSIN_PASSWORD")]
    kolaygelsin_password: Option<String>,
    /// sendeo API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_SENDEO_USERNAME")]
    sendeo_username: Option<String>,
    /// sendeo API password (placeholder, unused in 0.1.0).
    #[env("KARGO_SENDEO_PASSWORD")]
    sendeo_password: Option<String>,
    /// trendyol_express API user name (placeholder, unused in 0.1.0).
    #[env("KARGO_TRENDYOL_EXPRESS_USERNAME")]
    trendyol_express_username: Option<String>,
    /// trendyol_express API password (placeholder, unused in 0.1.0).
    #[env("KARGO_TRENDYOL_EXPRESS_PASSWORD")]
    trendyol_express_password: Option<String>,
}

impl KargoConfig {
    /// The default carrier, when `KARGO_DEFAULT_CARRIER` holds a valid code.
    #[must_use]
    pub fn default_carrier(&self) -> Option<Carrier> {
        self.default_carrier.parse().ok()
    }

    /// The configured credentials of a carrier.
    #[must_use]
    pub fn credentials(&self, carrier: Carrier) -> Credentials<'_> {
        let (username, password) = match carrier {
            Carrier::Yurtici => (&self.yurtici_username, &self.yurtici_password),
            Carrier::Aras => (&self.aras_username, &self.aras_password),
            Carrier::Mng => (&self.mng_username, &self.mng_password),
            Carrier::Ptt => (&self.ptt_username, &self.ptt_password),
            Carrier::Surat => (&self.surat_username, &self.surat_password),
            Carrier::UpsTr => (&self.ups_tr_username, &self.ups_tr_password),
            Carrier::Hepsijet => (&self.hepsijet_username, &self.hepsijet_password),
            Carrier::Kolaygelsin => (&self.kolaygelsin_username, &self.kolaygelsin_password),
            Carrier::Sendeo => (&self.sendeo_username, &self.sendeo_password),
            Carrier::TrendyolExpress => (&self.trendyol_express_username, &self.trendyol_express_password),
        };

        Credentials {
            username: username.as_deref(),
            password: password.as_deref(),
        }
    }
}

impl fmt::Debug for KargoConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = formatter.debug_struct("KargoConfig");

        debug
            .field("default_carrier", &self.default_carrier)
            .field("schedule_enabled", &self.schedule_enabled)
            .field("track_cron", &self.track_cron)
            .field("track_limit", &self.track_limit);

        for carrier in Carrier::ALL {
            debug.field(carrier.code(), &self.credentials(carrier));
        }

        debug.finish()
    }
}
