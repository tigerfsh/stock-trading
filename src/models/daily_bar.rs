use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct DailyBar {
    pub id: i64,
    pub instrument_id: i64,
    pub trade_date: String,
    pub open: i64,
    pub high: i64,
    pub low: i64,
    pub close: i64,
    pub volume: i64,
    pub amount: i64,
    #[default]
    pub adj_factor: f64,
    #[default]
    pub is_suspended: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
