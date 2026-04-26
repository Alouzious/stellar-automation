use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde_json::Value;

#[derive(Debug, sqlx::FromRow)]
pub struct EventRow {
    pub id: Uuid,
    pub source: String,
    pub foreign_id: String,
    pub dedupe_key: String,
    pub topic: String,
    pub payload_jsonb: Value,
    pub occurred_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

pub async fn insert(
    pool: &PgPool,
    source: &str,
    foreign_id: &str,
    dedupe_key: &str,
    topic: &str,
    payload: &Value,
    occurred_at: DateTime<Utc>,
) -> Result<Option<EventRow>> {
    // ON CONFLICT DO NOTHING — idempotent insert
    let event = sqlx::query_as!(
        EventRow,
        r#"INSERT INTO events_ingested
           (source, foreign_id, dedupe_key, topic, payload_jsonb, occurred_at)
           VALUES ($1, $2, $3, $4, $5, $6)
           ON CONFLICT (dedupe_key) DO NOTHING
           RETURNING id, source, foreign_id, dedupe_key, topic,
                     payload_jsonb, occurred_at, created_at"#,
        source,
        foreign_id,
        dedupe_key,
        topic,
        payload,
        occurred_at
    )
    .fetch_optional(pool)
    .await?;
    Ok(event)
}

pub async fn get_cursor(pool: &PgPool, source: &str) -> Result<Option<String>> {
    let row = sqlx::query!(
        "SELECT cursor FROM event_cursors WHERE source = $1",
        source
    )
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| r.cursor))
}

pub async fn save_cursor(
    pool: &PgPool,
    source: &str,
    cursor: &str,
) -> Result<()> {
    sqlx::query!(
        r#"INSERT INTO event_cursors (source, cursor)
           VALUES ($1, $2)
           ON CONFLICT (source) DO UPDATE
           SET cursor = $2, updated_at = NOW()"#,
        source,
        cursor
    )
    .execute(pool)
    .await?;
    Ok(())
}
