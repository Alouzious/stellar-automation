use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

#[derive(Debug, sqlx::FromRow)]
pub struct WorkspaceRow {
    pub id: Uuid,
    pub owner_user_id: Uuid,
    pub name: String,
    pub plan: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

pub async fn create(
    pool: &PgPool,
    owner_user_id: Uuid,
    name: &str,
) -> Result<WorkspaceRow> {
    let ws = sqlx::query_as!(
        WorkspaceRow,
        "INSERT INTO workspaces (owner_user_id, name)
         VALUES ($1, $2)
         RETURNING id, owner_user_id, name, plan, created_at, updated_at",
        owner_user_id,
        name
    )
    .fetch_one(pool)
    .await?;
    Ok(ws)
}

pub async fn find_by_owner(
    pool: &PgPool,
    owner_user_id: Uuid,
) -> Result<Vec<WorkspaceRow>> {
    let rows = sqlx::query_as!(
        WorkspaceRow,
        "SELECT id, owner_user_id, name, plan, created_at, updated_at
         FROM workspaces WHERE owner_user_id = $1
         ORDER BY created_at ASC",
        owner_user_id
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<WorkspaceRow>> {
    let ws = sqlx::query_as!(
        WorkspaceRow,
        "SELECT id, owner_user_id, name, plan, created_at, updated_at
         FROM workspaces WHERE id = $1",
        id
    )
    .fetch_optional(pool)
    .await?;
    Ok(ws)
}
