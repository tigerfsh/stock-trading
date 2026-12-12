use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("instruments", |table| {
            table.id();
            table.string("code");
            table.string("exchange");
            table.string("asset_type");
            table.string("name");
            table.string("industry").nullable();
            table.string("status").default("active");
            table.string("listed_at").nullable();
            table.big_integer("latest_price").default(0);
            table.double("change_pct").default(0.0);
            table.timestamps();
            table.unique(["code", "exchange"]);
            table.index(["asset_type", "status"]);
        })
        .await?;

    tx.schema()
        .create("daily_bars", |table| {
            table.id();
            table.foreign_id("instrument_id").constrained().cascade_on_delete();
            table.string("trade_date");
            table.big_integer("open");
            table.big_integer("high");
            table.big_integer("low");
            table.big_integer("close");
            table.big_integer("volume");
            table.big_integer("amount");
            table.double("adj_factor").default(1.0);
            table.boolean("is_suspended").default(false);
            table.timestamps();
            table.unique(["instrument_id", "trade_date"]);
            table.index(["trade_date", "instrument_id"]);
        })
        .await?;

    tx.schema()
        .create("strategies", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("description");
            table.string("asset_scope").default("all");
            table.string("visibility").default("public");
            table.boolean("is_system").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("strategy_versions", |table| {
            table.id();
            table.foreign_id("strategy_id").constrained().cascade_on_delete();
            table.big_integer("version");
            table.string("status").default("draft");
            table.json("dsl_json");
            table.string("schema_version").default("1.0");
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.timestamps();
            table.unique(["strategy_id", "version"]);
        })
        .await?;

    tx.schema()
        .create("analysis_jobs", |table| {
            table.id();
            table.string("uuid").unique();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("job_type");
            table.string("status").default("pending");
            table.integer("priority").default(0);
            table.string("payload_version").default("1.0");
            table.json("payload_json");
            table.json("result_json").nullable();
            table.string("idempotency_key").unique();
            table.integer("attempt_count").default(0);
            table.integer("max_attempts").default(3);
            table.string("claimed_by").nullable();
            table.string("lease_until").nullable();
            table.integer("progress").default(0);
            table.string("error_code").nullable();
            table.text("error_message").nullable();
            table.timestamps();
            table.index(["status", "priority", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("workers", |table| {
            table.string("id").primary();
            table.string("name");
            table.string("version");
            table.string("status").default("offline");
            table.json("capabilities");
            table.string("last_heartbeat_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("strategy_runs", |table| {
            table.id();
            table.string("uuid").unique();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("strategy_version_id").constrained();
            table.foreign_id("job_id").nullable().references("analysis_jobs").null_on_delete();
            table.string("data_version").nullable();
            table.string("engine_version").nullable();
            table.string("universe").default("all");
            table.integer("top_n").default(20);
            table.string("status").default("pending");
            table.json("summary_json").nullable();
            table.timestamps();
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("recommendations", |table| {
            table.id();
            table.foreign_id("strategy_run_id").constrained().cascade_on_delete();
            table.foreign_id("instrument_id").constrained();
            table.big_integer("rank");
            table.double("total_score");
            table.json("factor_scores");
            table.json("reason_json");
            table.json("risk_json");
            table.big_integer("current_price");
            table.big_integer("entry_low");
            table.big_integer("entry_high");
            table.big_integer("stop_loss");
            table.json("plan_json");
            table.timestamps();
            table.unique(["strategy_run_id", "instrument_id"]);
            table.index(["strategy_run_id", "rank"]);
        })
        .await?;

    tx.schema()
        .create("trade_plans", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("recommendation_id").nullable().references("recommendations").null_on_delete();
            table.foreign_id("instrument_id").constrained();
            table.foreign_id("strategy_version_id").constrained();
            table.string("status").default("active");
            table.big_integer("entry_low").nullable();
            table.big_integer("entry_high").nullable();
            table.big_integer("stop_loss").nullable();
            table.json("position_plan_json").nullable();
            table.string("valid_until").nullable();
            table.timestamps();
            table.index(["user_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("trade_plan_levels", |table| {
            table.id();
            table.foreign_id("trade_plan_id").constrained().cascade_on_delete();
            table.string("level_type");
            table.integer("sequence").default(0);
            table.big_integer("price");
            table.json("condition_json").nullable();
            table.double("position_pct").default(0.0);
            table.string("status").default("pending");
            table.timestamps();
            table.index(["trade_plan_id", "level_type", "sequence"]);
        })
        .await?;

    tx.schema()
        .create("holdings", |table| {
            table.id();
            table.foreign_id("portfolio_id").constrained().cascade_on_delete();
            table.foreign_id("instrument_id").constrained();
            table.big_integer("quantity").default(0);
            table.big_integer("available_quantity").default(0);
            table.big_integer("average_cost").default(0);
            table.string("opened_at").nullable();
            table.string("source").default("manual");
            table.timestamps();
            table.unique(["portfolio_id", "instrument_id"]);
        })
        .await?;

    tx.schema()
        .create("backtest_runs", |table| {
            table.id();
            table.string("uuid").unique();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("strategy_version_id").constrained();
            table.foreign_id("job_id").nullable().references("analysis_jobs").null_on_delete();
            table.string("data_version").nullable();
            table.string("engine_version").nullable();
            table.string("start_date");
            table.string("end_date");
            table.big_integer("initial_cash");
            table.string("status").default("pending");
            table.json("metrics_json").nullable();
            table.json("equity_curve_json").nullable();
            table.timestamps();
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("ai_conversations", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("conversation_type").default("explain");
            table.string("title");
            table.string("status").default("active");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ai_messages", |table| {
            table.id();
            table.foreign_id("conversation_id").constrained().cascade_on_delete();
            table.string("role");
            table.text("content");
            table.json("structured_json").nullable();
            table.string("model").nullable();
            table.big_integer("token_input").default(0);
            table.big_integer("token_output").default(0);
            table.double("cost_estimate").default(0.0);
            table.boolean("schema_valid").default(false);
            table.timestamps();
            table.index(["conversation_id", "created_at"]);
        })
        .await
}
