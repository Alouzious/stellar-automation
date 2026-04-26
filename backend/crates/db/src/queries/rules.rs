use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use serde_json::Value;

#[derive(Debug, sqlx::FromRow)]
pub struct RuleRow {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub wallet_id: Uuid,
    pub name: String,
    pub trigger_type: String,
    pub condition_jsonb: Value,
    pub action_jsonb: Value,
    pub priority: i32,
    pub cooldown_secs: i32,
    pub status: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

pub async fn create(
    pool: &PgPool,
    workspace_id: Uuid,
    wallet_id: Uuid,
    name: &str,
    trigger_type: &str,
    condition: &Value,
    action: &Value,
    cooldown_secs: i32,
) -> Result<RuleRow> {
    let rule = sqlx::query_as!(
        RuleRow,
        r#"INSERT INTO rules
           (workspace_id, wallet_id, name, trigger_type, condition_jsonb, action_jsonb, cooldown_secs)
           VALUES ($1, $2, $3, $4, $5, $6, $7)
           RETURNING id, workspace_id, wallet_id, name, trigger_type,
                     condition_jsonb, action_jsonb, priority, cooldown_secs,
                     status, created_at, updated_at"#,
        workspace_id,
        wallet_id,
        name,
        trigger_type,
        condition,
        action,
        cooldown_secs
    )
    .fetch_one(pool)
    .await?;
    Ok(rule)
}

pub async fn find_by_workspace(
    pool: &PgPool,
    workspace_id: Uuid,
) -> Result<Vec<RuleRow>> {
    let rows = sqlx::query_as!(
        RuleRow,
        r#"SELECT id, workspace_id, wallet_id, name, trigger_type,
                  condition_jsonb, action_jsonb, priority, cooldown_secs,
                  status, created_at, updated_at
           FROM rules WHERE workspace_id = $1
           ORDER BY priority DESC, created_at ASC"#,
        workspace_id
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn find_active_by_trigger(
    pool: &PgPool,
    trigger_type: &str,
) -> Result<Vec<RuleRow>> {
    let rows = sqlx::query_as!(
        RuleRow,
        r#"SELECT id, workspace_id, wallet_id, name, trigger_type,
                  condition_jsonb, action_jsonb, priority, cooldown_secs,
                  status, created_at, updated_at
           FROM rules WHERE trigger_type = $1 AND status = 'active'
           ORDER BY priority DESC"#,
        trigger_type
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<RuleRow>> {
    let rule = sqlx::query_as!(
        RuleRow,
        r#"SELECT id, workspace_id, wallet_id, name, trigger_type,
                  condition_jsonb, action_jsonb, priority, cooldown_secs,
                  status, created_at, updated_at
           FROM rules WHERE id = $1"#,
        id
    )
    .fetch_optional(pool)
    .await?;
    Ok(rule)
}

pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
) -> Result<()> {
    sqlx::query!(
        "UPDATE rules SET status = $1, updated_at = NOW() WHERE id = $2",
        status,
        id
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<()> {
    sqlx::query!("DELETE FROM rules WHERE id = $1", id)
        .execute(pool)
        .await?;
    Ok(())
}
