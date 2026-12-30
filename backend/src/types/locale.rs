use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct Locale {
    pub code: String,
    pub label: String,
    pub intl: String,
    pub is_default: bool,
}