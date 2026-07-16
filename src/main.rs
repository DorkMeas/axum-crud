mod handlers;
mod models;
mod routes;
mod state;

use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use state::AppState;

#[tokio::main]
async fn main() {

    let state: AppState = Arc::new(Mutex::new(Vec::new()));

    let app = routes::create_router(state);

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running...");
    println!("http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}