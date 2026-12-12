use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct AiMessage {
    pub id: i64,
    pub conversation_id: i64,
    pub role: String,
    pub content: String,
    pub structured_json: Option<serde_json::Value>,
    pub model: Option<String>,
    #[default]
    pub token_input: i64,
    #[default]
    pub token_output: i64,
    #[default]
    pub cost_estimate: f64,
    #[default]
    pub schema_valid: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
