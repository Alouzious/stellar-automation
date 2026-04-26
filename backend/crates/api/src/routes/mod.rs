use axum::{routing::{get, post, patch, delete}, Router};
use crate::state::AppState;
use crate::handlers;

pub fn build() -> Router<AppState> {
    Router::new()
        // Health
        .route("/health", get(handlers::health::health_check))
        // Auth
        .route("/v1/auth/challenge", post(handlers::auth::challenge))
        .route("/v1/auth/verify", post(handlers::auth::verify))
        .route("/v1/me", get(handlers::auth::me))
        // Wallets
        .route("/v1/wallets", post(handlers::wallets::create))
        .route("/v1/wallets", get(handlers::wallets::list))
        .route("/v1/wallets/:id", get(handlers::wallets::get))
        .route("/v1/wallets/:id/balance", get(handlers::wallets::balance))
        // Rules
        .route("/v1/rules", post(handlers::rules::create))
        .route("/v1/rules", get(handlers::rules::list))
        .route("/v1/rules/:id", get(handlers::rules::get))
        .route("/v1/rules/:id", patch(handlers::rules::update))
        .route("/v1/rules/:id", delete(handlers::rules::remove))
        .route("/v1/rules/:id/pause", post(handlers::rules::pause))
        .route("/v1/rules/:id/resume", post(handlers::rules::resume))
        .route("/v1/rules/:id/test", post(handlers::rules::test_rule))
        // Executions
        .route("/v1/executions", get(handlers::executions::list))
        .route("/v1/executions/:id", get(handlers::executions::get))
}
