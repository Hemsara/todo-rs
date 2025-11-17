use axum::Json;
use crate::models::todo::MessageResponse;

pub async fn root_handler() -> Json<MessageResponse> {
    Json(MessageResponse {
        message: "Hello JSON!".to_string(),
    })
}
