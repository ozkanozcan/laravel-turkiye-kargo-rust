use ::laravel::console::{Console, command};
use ::laravel::container::Inject;

use crate::Carrier;
use crate::integration::service::KargoService;

/// Refresh active shipments (those with a tracking number and a status that is not final) through the carrier drivers.
#[command("kargo:track")]
pub async fn track_shipments(
    /// The most shipments to refresh. Defaults to `KARGO_TRACK_LIMIT`.
    #[arg(long)]
    limit: Option<u64>,
    /// Only refresh the shipments of this carrier (a code such as `yurtici`).
    #[arg(long)]
    carrier: Option<String>,
    console: &mut Console,
    service: Inject<KargoService>,
) -> ::laravel::Result<u8> {
    let carrier = match carrier.as_deref().map(str::parse::<Carrier>).transpose() {
        Ok(carrier) => carrier,
        Err(error) => {
            console.error(error.to_string());

            return Ok(1);
        }
    };
    let limit = limit.unwrap_or(service.config().track_limit);
    let summary = service.refresh_active(limit, carrier).await?;

    console.info(format!(
        "Refreshed {} shipment(s), {} changed status. Skipped: {}. Failed: {}.",
        summary.refreshed, summary.changed, summary.skipped, summary.failed
    ));

    Ok(0)
}
