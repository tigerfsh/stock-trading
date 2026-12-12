use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct StrategyRun {
    pub id: i64,
    pub uuid: String,
    pub user_id: i64,
    pub strategy_version_id: i64,
    pub job_id: Option<i64>,
    pub data_version: Option<String>,
    pub engine_version: Option<String>,
    #[default]
    pub universe: String,
    #[default]
    pub top_n: i64,
    #[default]
    pub status: String,
    pub summary_json: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
