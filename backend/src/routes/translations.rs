use crate::{db::repository::translations as repo, AppState};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct TranslationsQuery {
    pub lang: Option<String>,
    pub ns: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new().route("/translations", get(get_translations))
}

async fn get_translations(
    State(state): State<AppState>,
    Query(query): Query<TranslationsQuery>,
) -> Result<Json<Value>, StatusCode> {
    let namespaces = expand_namespaces(query.ns.as_deref())?;

    let data = repo::find_by_namespaces(&state.pool, query.lang.as_deref(), &namespaces)
        .await
        .map_err(|e| {
            eprintln!("Failed to fetch translations: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(data))
}

fn expand_namespaces(raw: Option<&str>) -> Result<Vec<&str>, StatusCode> {
    let mut out = Vec::new();

    let items = raw
        .unwrap_or("@default")
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty());

    for tag in items {
        match tag {
            "@default" => out.extend(["header", "footer", "hero"]),
            t if t.starts_with('@') => return Err(StatusCode::BAD_REQUEST),
            ns => out.push(ns),
        }
    }

    if out.is_empty() {
        out.extend(["header", "footer", "hero"]);
    }

    out.sort_unstable();
    out.dedup();
    Ok(out)
}