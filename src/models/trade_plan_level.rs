use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct TradePlanLevel {
    pub id: i64,
    pub trade_plan_id: i64,
    pub level_type: String,
    #[default]
    pub sequence: i32,
    pub price: i64,
    pub condition_json: Option<serde_json::Value>,
    #[default]
    pub position_pct: f64,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
