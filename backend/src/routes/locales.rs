use crate::{db::repository::locales as repo, types::locale::Locale, AppState};
use axum::{extract::State, http::StatusCode, routing::get, Json, Router};

pub fn router() -> Router<AppState> {
    Router::new().route("/locales", get(list))
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<Locale>>, StatusCode> {
    let items = repo::find_all(&state.pool).await.map_err(|e| {
        eprintln!("Failed to fetch locales: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(items))
}