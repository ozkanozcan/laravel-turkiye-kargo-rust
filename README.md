# laravel-turkiye-kargo

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

> A community package, not an official Laravel package.

Turkish carriers for [Laravel Rust](https://laravel.com/rust): a carrier registry, public tracking links, tracking
number detection, one shipment status model for every carrier and a driver framework with a fake driver. This crate is
the Rust counterpart of the PHP package `ozkanozcan/laravel-turkiye-kargo`; both run the same test fixtures.

This package is not affiliated with any carrier. Carrier names are used only to identify the services.

> **Beta.** Laravel Rust is pre-1.0 and its API still changes. This crate follows it closely and may need updates
> between framework releases.

- **Carrier registry**: ten carriers with code, name, website and API driver status.
- **Tracking links**: `tracking_url(carrier, number)`, only for pages verified on each carrier's own site.
- **Detection**: `detect(number)` returns the carriers a number may belong to, with a confidence. Never a certainty.
- **Status model**: `ShipmentStatus` (English and Turkish labels), `TrackingEvent`, `Tracking`.
- **Drivers**: the `CarrierDriver` trait (create shipment, label, track, cancel, quote, all optional) and a `FakeDriver`.
  No real carrier driver is included yet.
- **Laravel Rust**: config, `shipments` and `shipment_events` tables and models, a status change event, the scheduled
  `kargo:track` command and a validation rule.

## Installation

```shell
cargo add laravel-turkiye-kargo
```

Register the provider in `src/app.rs`:

```rust
Application::configure().with_providers(|providers| {
    providers.add(laravel_turkiye_kargo::KargoServiceProvider);
})
```

The provider registers the config section, the migrations, the `KargoService` singleton, the `kargo:track` command and
its schedule. Create the tables:

```shell
laravel migrate
```

The crate needs a database backend: the default `sqlite` feature, or `postgres` / `mysql` with
`default-features = false` (see Feature flags). The
scheduler needs the usual `schedule:run` cron entry.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `KARGO_DEFAULT_CARRIER` | `yurtici` | The carrier code used when a call does not name one. |
| `KARGO_SCHEDULE_ENABLED` | `true` | Register the scheduled `kargo:track` task. |
| `KARGO_TRACK_CRON` | `*/15 * * * *` | The cron expression of that task. |
| `KARGO_TRACK_LIMIT` | `200` | The most shipments one `kargo:track` run refreshes. |
| `KARGO_<CODE>_USERNAME`, `KARGO_<CODE>_PASSWORD` | unset | Credential placeholders per carrier (`YURTICI`, `ARAS`, `MNG`, `PTT`, `SURAT`, `UPS_TR`, `HEPSIJET`, `KOLAYGELSIN`, `SENDEO`, `TRENDYOL_EXPRESS`). **Not used in 0.1.0**: no driver reads them yet. They never appear in `Debug` output. |

## Supported carriers

| Carrier | Code | Tracking link | API driver |
| --- | --- | --- | --- |
| Yurtiçi Kargo | `yurtici` | yes | planned |
| Aras Kargo | `aras` | yes | planned |
| MNG Kargo (DHL eCommerce Türkiye) | `mng` | yes (page only) | planned |
| PTT Kargo | `ptt` | yes (page only) | planned |
| Sürat Kargo | `surat` | yes (page only) | planned |
| UPS Türkiye | `ups_tr` | yes | planned |
| HepsiJET | `hepsijet` | no | planned |
| Kolay Gelsin | `kolaygelsin` | yes (page only) | planned |
| Sendeo | `sendeo` | no | planned |
| Trendyol Express | `trendyol_express` | yes | planned |

"Page only" means the carrier's tracking page takes the number through a form (often with a captcha), so the link opens
the page and the user types the number. "No" means no tracking page could be verified. Every link was checked on the
carrier's own site; see [`data/SOURCES.md`](data/SOURCES.md) for the date and what was seen.

## Usage

### Tracking links and detection

```rust
use laravel_turkiye_kargo::{Carrier, detect, tracking_url};

// Spaces and case are normalized.
assert_eq!(
    tracking_url(Carrier::UpsTr, "1z 999 aa1 0123456784").as_deref(),
    Some("https://www.ups.com/track?loc=tr_TR&tracknum=1Z999AA10123456784"),
);
// A page that cannot be prefilled gives the page URL.
assert_eq!(tracking_url(Carrier::Mng, "123456789012").as_deref(), Some("https://www.dhlecommerce.com.tr/gonderitakip"));
// No verified page, or a bad number: None.
assert_eq!(tracking_url(Carrier::Hepsijet, "1234567890"), None);

for candidate in detect("123456789012") {
    println!("{} {}%", candidate.carrier.name(), candidate.confidence); // MNG 40, Yurtiçi 30, Aras 20, Sürat 15
}
```

Formats are mostly undocumented, so the rules are conservative heuristics: several candidates come back, none above
90%, and `data/SOURCES.md` marks which rules rest on a carrier's own form and which are only observed. When you know the
carrier, pass it instead of detecting.

### Drivers and the fake driver

```rust
use laravel_turkiye_kargo::{Address, Carrier, CarrierDriver, FakeDriver, Parcel, ShipmentRequest};
use rust_decimal::Decimal;

let driver = FakeDriver::new(Carrier::Yurtici);
let request = ShipmentRequest::new(
    Address::new("Shop", "İstanbul", "Kadıköy", "Moda Cad. 1"),
    Address::new("Ayşe Yılmaz", "Ankara", "Çankaya", "Atatürk Blv. 2"),
    vec![Parcel::desi(Decimal::new(25, 1))], // 2.5 desi
)
.cash_on_delivery(Decimal::new(12950, 2)) // 129.50 TRY, never a float
.reference("ORDER-1001");

let shipment = driver.create_shipment(&request).await?;
let tracking = driver.track(&shipment.tracking_number).await?;
```

Implement `CarrierDriver` for your own carrier integration; every method is optional and answers `Unsupported` unless
you override it. Addresses use province and district names as Turkey writes them; an application that uses the
`laravel-turkiye` crate may fill them from its tables (optional, there is no dependency).

### Laravel Rust

```rust
use std::sync::Arc;

use laravel::model::create;
use laravel_turkiye_kargo::{Carrier, FakeDriver, KargoService, ShipmentRecord};

// At boot: give the service a driver per carrier.
let service = laravel::resolve::<KargoService>().await?;
service.extend(Carrier::Yurtici, Arc::new(FakeDriver::new(Carrier::Yurtici)));

let mut shipment = create!(ShipmentRecord {
    carrier: "yurtici",
    tracking_number: "1234567890",
    reference: "ORDER-1001",
})
.await?;

shipment.tracking_url();                  // the public tracking page
service.track(&mut shipment).await?;      // asks the driver, stores new events, updates the status
```

`kargo:track` does this for every active shipment (a tracking number and a status that is not final), the ones tracked
longest ago first. It is scheduled with `KARGO_TRACK_CRON`; run it yourself with `laravel kargo:track --limit=50
--carrier=yurtici`. Without a driver for a shipment's carrier the shipment is skipped.

When a refresh changes a status, `ShipmentStatusChanged { shipment_id, carrier, tracking_number, from, to }` is
dispatched:

```rust
#[laravel::event::listener]
async fn shipment_moved(event: laravel::event::Event<ShipmentStatusChanged>) {
    if event.to == ShipmentStatus::Delivered { /* ... */ }
}
```

The validation rule checks a tracking number, optionally for one carrier:

```rust
#[derive(Validate)]
struct Track {
    #[validate(required, TrackingNumber::with_carrier_field("carrier"))]
    number: String,
    carrier: Option<String>,
}
```

`TrackingNumber::new()` accepts any plausible number (3 to 40 letters and digits once whitespace is removed),
`TrackingNumber::for_carrier(Carrier::Yurtici)` also applies that carrier's own form limits.

### Statuses

`Created`, `PickedUp` (Kabul edildi), `InTransit` (Transferde), `AtBranch` (Dağıtım şubesinde), `OutForDelivery`
(Dağıtımda), `Delivered` (Teslim edildi), `DeliveryFailed` (Teslim edilemedi), `ReturnedToSender` (İade), `Cancelled`
and `Unknown`, each with `label_en()` and `label_tr()`. `Delivered`, `ReturnedToSender` and `Cancelled` are final.
A `TrackingEvent` keeps the carrier's own status text in `raw_status`.

## Need a carrier integration?

API drivers are added when a carrier provides documentation and sandbox access. If you are a carrier, or a company with
API access to one, open a GitHub issue. Professional integration and support is available from the author:
[https://www.ozkanozcan.com](https://www.ozkanozcan.com) (paid support).

## Data and legal

No carrier documentation or WSDL files are included in this package; its types are written from scratch. Tracking
links and detection rules come from each carrier's own public website (see [`data/SOURCES.md`](data/SOURCES.md)). Carrier
names and websites are used only to identify the services; this package is not affiliated with, endorsed by or
sponsored by any carrier.

## Feature flags

| Feature | Default | Enables |
| --- | --- | --- |
| `laravel` | yes | The integration: config, models, migrations, service, `kargo:track`, event, validation rule, provider. Enables `laravel-rust/database` but no backend. |
| `sqlite` | yes | `laravel-rust/database-sqlite`. |
| `postgres` | no | `laravel-rust/database-postgres`. |
| `mysql` | no | `laravel-rust/database-mysql`. |

`laravel-rust` 0.1.4 does not compile its `database` feature without a backend, so one of `sqlite` (default), `postgres` or
`mysql` must be on, or you enable a backend on `laravel-rust` yourself. For a PostgreSQL application:

```toml
laravel-turkiye-kargo = { version = "0.1", default-features = false, features = ["laravel", "postgres"] }
```

(`database-postgres` and `database-mysql` still work as aliases.)

The core compiles with `--no-default-features`.

## Testing

```shell
cargo test
cargo test --no-default-features
```

The tracking and detection tests are driven by `fixtures/tracking.json`, the same file the PHP package uses. The
integration tests use the framework's in-memory SQLite and application testing helpers with `FakeDriver`; nothing
touches a carrier. To change a link or a rule, update `data/SOURCES.md`, the fixture and `Carrier::tracking_page`
together.

## Türkçe

> Resmi bir Laravel paketi değil, topluluk paketidir.

[Laravel Rust](https://laravel.com/rust) için Türkiye kargo firmaları: firma kaydı, herkese açık takip bağlantıları,
takip numarasından firma tahmini, tüm firmalar için tek bir gönderi durum modeli ve sahte (fake) sürücülü bir sürücü
altyapısı. PHP paketi `ozkanozcan/laravel-turkiye-kargo` ile aynı tasarımı ve aynı test verilerini kullanır.

Bu paket hiçbir kargo firmasıyla bağlantılı değildir. Firma adları yalnızca hizmetleri tanımlamak için kullanılır.

- `tracking_url(carrier, numara)` yalnızca firmanın kendi sitesinde doğrulanmış takip sayfaları için bağlantı üretir.
  Numarayı yalnızca form (çoğu zaman captcha) ile alan sayfalarda sayfanın adresi döner.
- `detect(numara)` numaranın hangi firmalara ait olabileceğini güven yüzdesiyle listeler; kesin sonuç iddia etmez.
  Firmayı biliyorsanız doğrudan verin.
- `ShipmentStatus` durumları İngilizce ve Türkçe etiketlerle sunar: Kabul edildi, Transferde, Dağıtım şubesinde,
  Dağıtımda, Teslim edildi, Teslim edilemedi, İade.
- `CarrierDriver` ile kendi firma entegrasyonunuzu yazabilirsiniz (gönderi oluşturma, etiket, takip, iptal, fiyat
  sorgusu; hepsi isteğe bağlı). Tutarlar `rust_decimal` ile tutulur, ondalık sayı (float) kullanılmaz.
- Laravel Rust tarafında `shipments` ve `shipment_events` tabloları, durum değişince tetiklenen `ShipmentStatusChanged`
  olayı, zamanlanmış `kargo:track` komutu ve takip numarası doğrulama kuralı gelir.

### Kargo entegrasyonu mu lazım?

API sürücüleri, kargo firması dokümantasyon ve sandbox erişimi sağladığında eklenir. Kargo firmasıysanız ya da bir
firmanın API erişimine sahip bir şirketseniz GitHub'da bir issue açın. Profesyonel entegrasyon ve destek yazardan
alınabilir: [https://www.ozkanozcan.com](https://www.ozkanozcan.com) (ücretli destek).

### Veri ve hukuk

Pakete hiçbir kargo firmasının dokümanı veya WSDL dosyası dahil değildir; tipler sıfırdan yazılmıştır. Bağlantılar ve
tahmin kuralları firmaların kendi herkese açık sitelerinden alınmıştır (bkz. [`data/SOURCES.md`](data/SOURCES.md)).

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-turkiye-kargo-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE).
