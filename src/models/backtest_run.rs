use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct BacktestRun {
    pub id: i64,
    pub uuid: String,
    pub user_id: i64,
    pub strategy_version_id: i64,
    pub job_id: Option<i64>,
    pub data_version: Option<String>,
    pub engine_version: Option<String>,
    pub start_date: String,
    pub end_date: String,
    pub initial_cash: i64,
    #[default]
    pub status: String,
    pub metrics_json: Option<serde_json::Value>,
    pub equity_curve_json: Option<serde_json::Value>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
