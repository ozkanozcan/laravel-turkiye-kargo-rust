# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.3.2] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.3 to 0.4 (`laravel-rust = ">=0.3, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.3.1] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.3 (`laravel-rust = ">=0.3, <0.5"`). No code
  changes; the package builds and its tests pass on 0.4.

## [0.3.0] - 2026-12-09

### Changed

- Requires Laravel Rust 0.3 (`laravel-rust = "0.3"`), which replaced sqlx with its own database drivers. The
  integration uses the renamed `laravel::db` types (`Transaction`, `Connection`, `Row`). Applications on Laravel
  Rust 0.2 or older stay on the previous release of this package.

## [0.2.0] - 2026-12-05

### Changed

- **Breaking:** the `laravel` feature now requires Laravel Rust 0.2 (`laravel-rust = "0.2"`). Laravel Rust
  0.2 changed how embedded migrations are declared, so this release no longer builds against 0.1. Applications
  on Laravel Rust 0.1 stay on the previous release. The framework-independent core is unchanged.

## [0.1.1] - 2026-12-02

### Changed

- The database backend is now chosen by the application: `laravel` enables only `laravel-rust/database`, and the new features `sqlite` (default), `postgres` and `mysql` enable the backend. `default-features = false, features = ["laravel", "postgres"]` builds without SQLite. `database-postgres` and `database-mysql` stay as aliases. The crate's tests keep using the in-memory SQLite through a dev-dependency.

## [0.1.0] - 2026-12-02

First release, the Rust counterpart of the PHP package `ozkanozcan/laravel-turkiye-kargo`.

### Added

- Carrier registry (`Carrier`): Yurtiçi, Aras, MNG (DHL eCommerce Türkiye), PTT, Sürat, UPS Türkiye, HepsiJET, Kolay
  Gelsin, Sendeo and Trendyol Express, with names, websites and API driver status (`planned` for all).
- `tracking_url`: public tracking links, only for pages verified on the carriers' own sites (`data/SOURCES.md`), with
  `prefill = false` for pages that take the number through a form.
- `detect`: conservative tracking number detection that returns several candidates with a confidence.
- `ShipmentStatus` with English and Turkish labels, `TrackingEvent`, `Tracking`.
- Driver framework: `CarrierDriver` with optional `create_shipment`, `label`, `track`, `cancel` and `quote`,
  `Capabilities`, request and response types with `rust_decimal` money, and `FakeDriver`.
- Laravel Rust integration (`laravel` feature): `KargoConfig`, `shipments` and `shipment_events` migrations and models,
  `KargoService`, the `ShipmentStatusChanged` event, the scheduled `kargo:track` command, the `TrackingNumber`
  validation rule and `KargoServiceProvider`.
- `fixtures/tracking.json`, shared with the PHP package.
