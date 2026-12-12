use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct StrategyVersion {
    pub id: i64,
    pub strategy_id: i64,
    pub version: i64,
    #[default]
    pub status: String,
    pub dsl_json: serde_json::Value,
    #[default]
    pub schema_version: String,
    pub created_by: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
