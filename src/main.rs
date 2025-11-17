use axum::{Router, routing::get};
use std::net::SocketAddr;
use tokio::net::TcpListener;

use axum::Json;
use serde::Serialize;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = TcpListener::bind(addr).await.unwrap();

    println!("Server running on {}", addr);
    axum::serve(listener, app).await.unwrap();
}

#[derive(Serialize)]
struct ApiResponse {
    message: &'static str,
}

async fn root() -> Json<ApiResponse> {
    Json(ApiResponse {
        message: "Welcome to the Todo API!",
    })
}
