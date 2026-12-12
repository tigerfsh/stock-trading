use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Strategy {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub owner_user_id: Option<i64>,
    #[default]
    pub asset_scope: String,
    #[default]
    pub visibility: String,
    #[default]
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
