use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shipment_events", |table| {
            table.id();
            table.foreign_id("shipment_id").constrained().cascade_on_delete();
            // The unified status code.
            table.string("status").length(32);
            // The carrier's own status text or code.
            table.string("raw_status");
            table.string("description").nullable();
            table.string("location").nullable();
            // When it happened, according to the carrier.
            table.timestamp("occurred_at").nullable();
            table.timestamps();
            table.index(["shipment_id", "occurred_at"]);
        })
        .await
}
