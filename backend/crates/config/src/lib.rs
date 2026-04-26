use dotenvy::dotenv;
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    // Server
    pub api_port: u16,
    pub api_host: String,

    // Database
    pub database_url: String,

    // Redis
    pub redis_url: String,

    // Stellar
    pub stellar_network: String,
    pub stellar_rpc_url: String,
    pub horizon_url: String,

    // Auth
    pub jwt_secret: String,

    // Automation wallet
    pub automation_wallet_public_key: String,
    pub automation_wallet_secret_key: String,

    // Execution settings
    pub min_automation_balance_xlm: f64,
    pub target_automation_balance_xlm: f64,
    pub max_execution_retries: u32,
    pub retry_delay_secs: u64,

    // Webhooks
    pub webhook_signing_secret: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv().ok();

        Self {
            api_port: env::var("API_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("API_PORT must be a number"),
            api_host: env::var("API_HOST")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            database_url: env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set"),
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            stellar_network: env::var("STELLAR_NETWORK")
                .unwrap_or_else(|_| "testnet".to_string()),
            stellar_rpc_url: env::var("STELLAR_RPC_URL")
                .unwrap_or_else(|_| "https://soroban-testnet.stellar.org".to_string()),
            horizon_url: env::var("HORIZON_URL")
                .unwrap_or_else(|_| "https://horizon-testnet.stellar.org".to_string()),
            jwt_secret: env::var("JWT_SECRET")
                .expect("JWT_SECRET must be set"),
            automation_wallet_public_key: env::var("AUTOMATION_WALLET_PUBLIC_KEY")
                .unwrap_or_default(),
            automation_wallet_secret_key: env::var("AUTOMATION_WALLET_SECRET_KEY")
                .unwrap_or_default(),
            min_automation_balance_xlm: env::var("MIN_AUTOMATION_BALANCE_XLM")
                .unwrap_or_else(|_| "5.0".to_string())
                .parse()
                .unwrap_or(5.0),
            target_automation_balance_xlm: env::var("TARGET_AUTOMATION_BALANCE_XLM")
                .unwrap_or_else(|_| "20.0".to_string())
                .parse()
                .unwrap_or(20.0),
            max_execution_retries: env::var("MAX_EXECUTION_RETRIES")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            retry_delay_secs: env::var("RETRY_DELAY_SECS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
            webhook_signing_secret: env::var("WEBHOOK_SIGNING_SECRET")
                .unwrap_or_default(),
        }
    }
}
