use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct AiConversation {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub conversation_type: String,
    pub title: String,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
