use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("portfolios", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.timestamps();
            table.unique(["user_id", "name"]);
            table.index(["user_id", "created_at"]);
        })
        .await
}
