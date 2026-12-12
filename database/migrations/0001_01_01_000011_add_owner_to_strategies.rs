use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("strategies", |table| {
            table
                .foreign_id("owner_user_id")
                .nullable()
                .references("users")
                .null_on_delete();
        })
        .await
}
