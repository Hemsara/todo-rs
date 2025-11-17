use crate::db::DbPool;
use crate::handlers::todo::create_todo;
use crate::handlers::todo::root_handler;
use axum::{routing::get, Router};

pub fn todo_routes() -> Router<DbPool> {
    Router::new()
        .route("/todos", get(root_handler))
        .route("/create-todo", axum::routing::post(create_todo))
}
