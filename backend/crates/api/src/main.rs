use std::net::SocketAddr;
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod routes;
mod handlers;
mod middleware;
mod errors;
mod state;

#[tokio::main]
async fn main() {
    // Load env + tracing
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = config::Config::from_env();

    // Connect to Postgres
    let pool = db::connect(&cfg.database_url)
        .await
        .expect("Failed to connect to Postgres");

    // Run migrations
    db::run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    let state = state::AppState::new(pool, cfg.clone());

    let app = Router::new()
        .merge(routes::build())
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.api_port));
    tracing::info!("API server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
