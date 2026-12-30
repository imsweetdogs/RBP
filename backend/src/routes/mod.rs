mod locales;
mod translations;

use crate::AppState;
use axum::Router;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(locales::router())
        .merge(translations::router())
}