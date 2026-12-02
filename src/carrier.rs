//! The carrier registry.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::KargoError;

/// A carrier in the registry. The codes are the same in the PHP package.
///
/// Names are used only to identify the services; this crate is not affiliated with any carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Carrier {
    /// Yurtici Kargo.
    Yurtici,
    /// Aras Kargo.
    Aras,
    /// MNG Kargo, now DHL eCommerce Turkiye.
    Mng,
    /// PTT Kargo.
    Ptt,
    /// Surat Kargo.
    Surat,
    /// UPS Turkiye.
    UpsTr,
    /// HepsiJET.
    Hepsijet,
    /// Kolay Gelsin.
    Kolaygelsin,
    /// Sendeo.
    Sendeo,
    /// Trendyol Express.
    TrendyolExpress,
}

/// How far a carrier's API driver is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriverStatus {
    /// No driver yet. Drivers are added when a carrier provides documentation and sandbox access.
    Planned,
    /// A driver is being written.
    InProgress,
    /// A driver ships with the crate.
    Available,
}

impl DriverStatus {
    /// The lowercase code, the same as the serialized form.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::InProgress => "in_progress",
            Self::Available => "available",
        }
    }
}

/// A carrier's public tracking page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackingPage {
    /// The page URL. When [`prefill`](Self::prefill) is `true` it contains `{number}` once; otherwise it is the page
    /// where the user types the number.
    pub template: &'static str,
    /// Whether the page opens the result for a number given in the URL. `false` when the carrier's page takes the
    /// number only through a form or a captcha.
    pub prefill: bool,
}

/// The placeholder in a prefilling [`TrackingPage::template`].
pub const NUMBER_PLACEHOLDER: &str = "{number}";

impl Carrier {
    /// Every carrier, in registry order.
    pub const ALL: [Self; 10] = [
        Self::Yurtici,
        Self::Aras,
        Self::Mng,
        Self::Ptt,
        Self::Surat,
        Self::UpsTr,
        Self::Hepsijet,
        Self::Kolaygelsin,
        Self::Sendeo,
        Self::TrendyolExpress,
    ];

    /// The snake_case code: `yurtici`, `aras`, `mng`, `ptt`, `surat`, `ups_tr`, `hepsijet`, `kolaygelsin`, `sendeo`
    /// or `trendyol_express`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Yurtici => "yurtici",
            Self::Aras => "aras",
            Self::Mng => "mng",
            Self::Ptt => "ptt",
            Self::Surat => "surat",
            Self::UpsTr => "ups_tr",
            Self::Hepsijet => "hepsijet",
            Self::Kolaygelsin => "kolaygelsin",
            Self::Sendeo => "sendeo",
            Self::TrendyolExpress => "trendyol_express",
        }
    }

    /// The display name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Yurtici => "Yurtiçi Kargo",
            Self::Aras => "Aras Kargo",
            Self::Mng => "MNG Kargo (DHL eCommerce Türkiye)",
            Self::Ptt => "PTT Kargo",
            Self::Surat => "Sürat Kargo",
            Self::UpsTr => "UPS Türkiye",
            Self::Hepsijet => "HepsiJET",
            Self::Kolaygelsin => "Kolay Gelsin",
            Self::Sendeo => "Sendeo",
            Self::TrendyolExpress => "Trendyol Express",
        }
    }

    /// The carrier's website.
    #[must_use]
    pub const fn website(self) -> &'static str {
        match self {
            Self::Yurtici => "https://www.yurticikargo.com",
            Self::Aras => "https://www.araskargo.com.tr",
            Self::Mng => "https://www.dhlecommerce.com.tr",
            Self::Ptt => "https://www.ptt.gov.tr",
            Self::Surat => "https://www.suratkargo.com.tr",
            Self::UpsTr => "https://www.ups.com",
            Self::Hepsijet => "https://www.hepsijet.com",
            Self::Kolaygelsin => "https://kolaygelsin.com",
            Self::Sendeo => "https://www.sendeo.com.tr",
            Self::TrendyolExpress => "https://trendyolexpress.com",
        }
    }

    /// The public tracking page, when its URL was verified on the carrier's own site (see `data/SOURCES.md`).
    #[must_use]
    pub const fn tracking_page(self) -> Option<TrackingPage> {
        match self {
            Self::Yurtici => Some(TrackingPage {
                template: "https://www.yurticikargo.com/tr/online-servisler/gonderi-sorgula?code={number}",
                prefill: true,
            }),
            Self::Aras => Some(TrackingPage {
                template: "https://kargotakip.araskargo.com.tr/mainpage.aspx?code={number}",
                prefill: true,
            }),
            Self::Mng => Some(TrackingPage {
                template: "https://www.dhlecommerce.com.tr/gonderitakip",
                prefill: false,
            }),
            Self::Ptt => Some(TrackingPage {
                template: "https://www.ptt.gov.tr/",
                prefill: false,
            }),
            Self::Surat => Some(TrackingPage {
                template: "https://www.suratkargo.com.tr/KargoTakip/",
                prefill: false,
            }),
            Self::UpsTr => Some(TrackingPage {
                template: "https://www.ups.com/track?loc=tr_TR&tracknum={number}",
                prefill: true,
            }),
            Self::Kolaygelsin => Some(TrackingPage {
                template: "https://kolaygelsin.com/tracking",
                prefill: false,
            }),
            Self::TrendyolExpress => Some(TrackingPage {
                template: "https://kargotakip.trendyol.com/?orderNumber={number}",
                prefill: true,
            }),
            Self::Hepsijet | Self::Sendeo => None,
        }
    }

    /// How far the carrier's API driver is. `Planned` for every carrier in 0.1.
    #[must_use]
    pub const fn driver_status(self) -> DriverStatus {
        DriverStatus::Planned
    }

    /// Whether a tracking number of this shape can belong to the carrier. Only constraints the carrier's own tracking
    /// form states are checked: Yurtici accepts digits only, 16 at most; MNG/DHL eCommerce accepts 3 to 30
    /// characters. Every other carrier accepts any valid tracking number.
    #[must_use]
    pub fn accepts(self, number: &str) -> bool {
        let Some(number) = crate::tracking::normalize(number) else {
            return false;
        };

        match self {
            Self::Yurtici => number.len() <= 16 && number.bytes().all(|byte| byte.is_ascii_digit()),
            Self::Mng => number.len() <= 30,
            _ => true,
        }
    }
}

impl fmt::Display for Carrier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code())
    }
}

impl FromStr for Carrier {
    type Err = KargoError;

    /// Parses a code, ignoring case and surrounding whitespace.
    fn from_str(code: &str) -> Result<Self, Self::Err> {
        let code = code.trim().to_ascii_lowercase();

        Self::ALL
            .into_iter()
            .find(|carrier| carrier.code() == code)
            .ok_or(KargoError::UnknownCarrier(code))
    }
}
