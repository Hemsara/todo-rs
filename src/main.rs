use axum::Router;
mod db;
mod handlers;
mod models;
mod routes;
mod schema;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_pool = db::init_db_pool(); 
    let app = Router::new()
        .nest("/", routes::todo_routes())
        .with_state(db_pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running at http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
