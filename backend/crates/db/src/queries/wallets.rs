use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

#[derive(Debug, sqlx::FromRow)]
pub struct WalletRow {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub public_key: String,
    pub kind: String,
    pub network: String,
    pub custody_mode: String,
    pub status: String,
    pub created_at: chrono::DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct WalletBalanceRow {
    pub wallet_id: Uuid,
    pub available_xlm: sqlx::types::BigDecimal,
    pub reserve_floor_xlm: sqlx::types::BigDecimal,
    pub target_reserve_xlm: sqlx::types::BigDecimal,
    pub last_synced_at: chrono::DateTime<Utc>,
}

pub async fn create(
    pool: &PgPool,
    workspace_id: Uuid,
    public_key: &str,
    kind: &str,
    network: &str,
) -> Result<WalletRow> {
    let wallet = sqlx::query_as!(
        WalletRow,
        "INSERT INTO wallets (workspace_id, public_key, kind, network)
         VALUES ($1, $2, $3, $4)
         RETURNING id, workspace_id, public_key, kind, network, custody_mode, status, created_at",
        workspace_id,
        public_key,
        kind,
        network
    )
    .fetch_one(pool)
    .await?;

    // Create initial balance record
    sqlx::query!(
        "INSERT INTO wallet_balances (wallet_id) VALUES ($1) ON CONFLICT DO NOTHING",
        wallet.id
    )
    .execute(pool)
    .await?;

    Ok(wallet)
}

pub async fn find_by_workspace(
    pool: &PgPool,
    workspace_id: Uuid,
) -> Result<Vec<WalletRow>> {
    let rows = sqlx::query_as!(
        WalletRow,
        "SELECT id, workspace_id, public_key, kind, network, custody_mode, status, created_at
         FROM wallets WHERE workspace_id = $1 ORDER BY created_at ASC",
        workspace_id
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<WalletRow>> {
    let wallet = sqlx::query_as!(
        WalletRow,
        "SELECT id, workspace_id, public_key, kind, network, custody_mode, status, created_at
         FROM wallets WHERE id = $1",
        id
    )
    .fetch_optional(pool)
    .await?;
    Ok(wallet)
}

pub async fn get_balance(
    pool: &PgPool,
    wallet_id: Uuid,
) -> Result<Option<WalletBalanceRow>> {
    let balance = sqlx::query_as!(
        WalletBalanceRow,
        "SELECT wallet_id, available_xlm, reserve_floor_xlm, target_reserve_xlm, last_synced_at
         FROM wallet_balances WHERE wallet_id = $1",
        wallet_id
    )
    .fetch_optional(pool)
    .await?;
    Ok(balance)
}
