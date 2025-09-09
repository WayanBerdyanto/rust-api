use std::net::SocketAddr;
use tokio::net::TcpListener;

mod api;
mod domain;
mod infra;
mod services;

#[tokio::main]
async fn main() {
    // init logger
    tracing_subscriber::fmt().init();

    // load routes
    let app = api::routes::create_routes();

    let addr: SocketAddr = "0.0.0.0:3000".parse().unwrap();
    let listener = TcpListener::bind(addr).await.unwrap();

    tracing::info!("🚀 Server running at {}", addr);

    axum::serve(listener, app)
        .await
        .unwrap();
}
