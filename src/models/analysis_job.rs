use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct AnalysisJob {
    pub id: i64,
    pub uuid: String,
    pub user_id: Option<i64>,
    pub job_type: String,
    #[default]
    pub status: String,
    #[default]
    pub priority: i32,
    #[default]
    pub payload_version: String,
    pub payload_json: serde_json::Value,
    pub result_json: Option<serde_json::Value>,
    pub idempotency_key: String,
    #[default]
    pub attempt_count: i32,
    #[default]
    pub max_attempts: i32,
    pub claimed_by: Option<String>,
    pub lease_until: Option<String>,
    pub next_attempt_at: Option<String>,
    #[default]
    pub progress: i32,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
