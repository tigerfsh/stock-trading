use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.string("role").default("user");
            table.string("status").default("active");
            table.integer("ai_daily_quota").default(50);
            table.timestamps();
        })
        .await
}
