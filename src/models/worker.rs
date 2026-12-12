use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Worker {
    pub id: String,
    pub name: String,
    pub version: String,
    #[default]
    pub status: String,
    pub capabilities: serde_json::Value,
    pub last_heartbeat_at: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
