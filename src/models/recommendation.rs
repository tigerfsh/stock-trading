use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Recommendation {
    pub id: i64,
    pub strategy_run_id: i64,
    pub instrument_id: i64,
    pub rank: i64,
    pub total_score: f64,
    pub factor_scores: serde_json::Value,
    pub reason_json: serde_json::Value,
    pub risk_json: serde_json::Value,
    pub current_price: i64,
    pub entry_low: i64,
    pub entry_high: i64,
    pub stop_loss: i64,
    pub plan_json: serde_json::Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
