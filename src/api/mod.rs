use axum::{
    Router,
    routing::{get, post},
};

mod health;
mod query;
mod root;

pub fn router() -> Router {
    Router::new()
        .route("/", post(root::root))
        .route("/health", get(health::health))
        .route("/query", post(query::query_handler))
}
