use crate::handlers::todo::root_handler;
use axum::{Router, routing::get};

pub fn todo_routes() -> Router {
    Router::new().route("/todos", get(root_handler))
}
