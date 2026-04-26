use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

#[derive(Debug, sqlx::FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub stellar_address: String,
    pub email: Option<String>,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

pub async fn find_by_stellar_address(
    pool: &PgPool,
    stellar_address: &str,
) -> Result<Option<UserRow>> {
    let user = sqlx::query_as!(
        UserRow,
        "SELECT id, stellar_address, email, created_at, updated_at
         FROM users WHERE stellar_address = $1",
        stellar_address
    )
    .fetch_optional(pool)
    .await?;
    Ok(user)
}

pub async fn create(
    pool: &PgPool,
    stellar_address: &str,
    email: Option<&str>,
) -> Result<UserRow> {
    let user = sqlx::query_as!(
        UserRow,
        "INSERT INTO users (stellar_address, email)
         VALUES ($1, $2)
         ON CONFLICT (stellar_address) DO UPDATE SET updated_at = NOW()
         RETURNING id, stellar_address, email, created_at, updated_at",
        stellar_address,
        email
    )
    .fetch_one(pool)
    .await?;
    Ok(user)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<UserRow>> {
    let user = sqlx::query_as!(
        UserRow,
        "SELECT id, stellar_address, email, created_at, updated_at
         FROM users WHERE id = $1",
        id
    )
    .fetch_optional(pool)
    .await?;
    Ok(user)
}
