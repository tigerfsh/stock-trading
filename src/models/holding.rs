use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Holding {
    pub id: i64,
    pub portfolio_id: i64,
    pub instrument_id: i64,
    #[default]
    pub quantity: i64,
    #[default]
    pub available_quantity: i64,
    #[default]
    pub average_cost: i64,
    pub opened_at: Option<String>,
    #[default]
    pub source: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
