use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Instrument {
    pub id: i64,
    pub code: String,
    pub exchange: String,
    pub asset_type: String,
    pub name: String,
    pub industry: Option<String>,
    #[default]
    pub status: String,
    pub listed_at: Option<String>,
    #[default]
    pub latest_price: i64,
    #[default]
    pub change_pct: f64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
