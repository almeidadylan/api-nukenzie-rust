mod routes;
mod controllers;
mod database;

use std::net::SocketAddr;
use routes::app_routes::app_router;
use database::index::Database;
use database::index::init_db;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");

    // banco de dados
    let db = init_db();

    let app_state = AppState { db };

    // Rotas
    let app = app_router(app_state);

    let addr: SocketAddr = "0.0.0.0:3001".parse().unwrap();
    tracing::info!("HTTP listening on http://{addr}");

    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;
    Ok(())
}
