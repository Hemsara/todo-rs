use crate::db::DbPool;
use crate::models::dto::create::CreateTodo;
use crate::models::response::MessageResponse;
use crate::models::todo::{NewTodo, Todo};
use crate::schema::todos;
use axum::extract::State;
use axum::Json;
use diesel::prelude::*;

pub async fn root_handler() -> Json<MessageResponse> {
    Json(MessageResponse {
        message: "Hello JSON!".to_string(),
    })
}

pub async fn create_todo(
    State(pool): State<DbPool>,
    Json(payload): Json<CreateTodo>,
) -> Json<Todo> {
    let new_todo = NewTodo {
        title: payload.title,
        description: payload.description,
        completed: false,
    };

    let mut conn = pool.get().expect("Failed to get DB connection");

    let todo = diesel::insert_into(todos::table)
        .values(&new_todo)
        .returning(Todo::as_returning())
        .get_result(&mut conn)
        .expect("Failed to insert todo");

    Json(todo)
}
