mod routes;
mod controllers;

use std::net::SocketAddr;

use routes::app_routes::app_router;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");

    // Rotas
    let app = app_router();

    let addr: SocketAddr = "0.0.0.0:3001".parse().unwrap();
    tracing::info!("HTTP listening on http://{addr}");

    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;
    Ok(())
}
