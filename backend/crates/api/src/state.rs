use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    #[allow(dead_code)]
    pub config: Arc<config::Config>,
}

impl AppState {
    pub fn new(db: PgPool, config: config::Config) -> Self {
        Self {
            db,
            config: Arc::new(config),
        }
    }
}
