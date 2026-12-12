use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("analysis_jobs", |table| {
            table.string("next_attempt_at").nullable();
            table.index(["status", "next_attempt_at"]);
        })
        .await
}
