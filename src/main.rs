mod auth;
mod database;
mod handlers;
mod models;
mod routes;

use dotenv::dotenv;
use std::{env, net::SocketAddr};

use axum::serve;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // Load .env
    dotenv().ok();

    println!("======================================");
    println!(" IAM Platform Starting...");
    println!("======================================");

    // Connect to PostgreSQL
    let _pool = database::connect_db().await;

    println!("Database Connected");

    // Create router
    let app = routes::create_router();

    // Read port from .env (default: 3000)
    let port = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("Invalid PORT");

    let addr = SocketAddr::from(([127, 0, 0, 1], port));

    println!("======================================");
    println!("Server running on http://{}", addr);
    println!("======================================");

    let listener = TcpListener::bind(addr)
        .await
        .expect("Failed to bind address");

    serve(listener, app)
        .await
        .expect("Server failed");
}