use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use serde_json::Value;

#[derive(Debug, sqlx::FromRow)]
pub struct ExecutionRow {
    pub id: Uuid,
    pub rule_id: Uuid,
    pub event_id: Option<Uuid>,
    pub idempotency_key: String,
    pub status: String,
    pub simulation_jsonb: Option<Value>,
    pub tx_hash: Option<String>,
    pub fee_xlm: Option<sqlx::types::BigDecimal>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: chrono::DateTime<Utc>,
    pub finished_at: Option<chrono::DateTime<Utc>>,
}

pub async fn create(
    pool: &PgPool,
    rule_id: Uuid,
    event_id: Option<Uuid>,
    idempotency_key: &str,
) -> Result<ExecutionRow> {
    let exec = sqlx::query_as!(
        ExecutionRow,
        r#"INSERT INTO executions (rule_id, event_id, idempotency_key)
           VALUES ($1, $2, $3)
           RETURNING id, rule_id, event_id, idempotency_key, status,
                     simulation_jsonb, tx_hash, fee_xlm, error_code,
                     error_message, started_at, finished_at"#,
        rule_id,
        event_id,
        idempotency_key
    )
    .fetch_one(pool)
    .await?;
    Ok(exec)
}

pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    status: &str,
    tx_hash: Option<&str>,
    error_code: Option<&str>,
    error_message: Option<&str>,
) -> Result<()> {
    let is_terminal = status == "success" || status == "failed";
    sqlx::query!(
        r#"UPDATE executions
           SET status = $1,
               tx_hash = $2,
               error_code = $3,
               error_message = $4,
               finished_at = CASE WHEN $5 THEN NOW() ELSE NULL END
           WHERE id = $6"#,
        status,
        tx_hash,
        error_code,
        error_message,
        is_terminal,
        id
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_by_rule(
    pool: &PgPool,
    rule_id: Uuid,
    limit: i64,
) -> Result<Vec<ExecutionRow>> {
    let rows = sqlx::query_as!(
        ExecutionRow,
        r#"SELECT id, rule_id, event_id, idempotency_key, status,
                  simulation_jsonb, tx_hash, fee_xlm, error_code,
                  error_message, started_at, finished_at
           FROM executions WHERE rule_id = $1
           ORDER BY started_at DESC LIMIT $2"#,
        rule_id,
        limit
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn find_by_workspace(
    pool: &PgPool,
    workspace_id: Uuid,
    limit: i64,
) -> Result<Vec<ExecutionRow>> {
    let rows = sqlx::query_as!(
        ExecutionRow,
        r#"SELECT e.id, e.rule_id, e.event_id, e.idempotency_key, e.status,
                  e.simulation_jsonb, e.tx_hash, e.fee_xlm, e.error_code,
                  e.error_message, e.started_at, e.finished_at
           FROM executions e
           JOIN rules r ON r.id = e.rule_id
           WHERE r.workspace_id = $1
           ORDER BY e.started_at DESC LIMIT $2"#,
        workspace_id,
        limit
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn exists_by_idempotency_key(
    pool: &PgPool,
    key: &str,
) -> Result<bool> {
    let row = sqlx::query!(
        "SELECT COUNT(*)::bigint as count FROM executions WHERE idempotency_key = $1",
        key
    )
    .fetch_one(pool)
    .await?;
    Ok(row.count.unwrap_or(0) > 0)
}
