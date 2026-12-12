use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct TradePlan {
    pub id: i64,
    pub user_id: i64,
    pub recommendation_id: Option<i64>,
    pub instrument_id: i64,
    pub strategy_version_id: i64,
    #[default]
    pub status: String,
    pub entry_low: Option<i64>,
    pub entry_high: Option<i64>,
    pub stop_loss: Option<i64>,
    pub position_plan_json: Option<serde_json::Value>,
    pub valid_until: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
