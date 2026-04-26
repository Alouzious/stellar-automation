use anyhow::Result;
use sqlx::PgPool;
use redis::aio::MultiplexedConnection;
use stellar_client::HorizonClient;
use db::queries::events;
use queue::{STREAM_EVENTS, publish};
use types::EventQueueMessage;
use uuid::Uuid;
use chrono::Utc;

pub struct HorizonIngestor {
    pool: PgPool,
    redis: MultiplexedConnection,
    horizon: HorizonClient,
    wallet_public_key: String,
}

impl HorizonIngestor {
    pub fn new(
        pool: PgPool,
        redis: MultiplexedConnection,
        horizon: HorizonClient,
        wallet_public_key: String,
    ) -> Self {
        Self { pool, redis, horizon, wallet_public_key }
    }

    pub async fn run(&mut self) -> Result<()> {
        tracing::info!("Starting Horizon ingestor for {}", self.wallet_public_key);

        loop {
            match self.poll().await {
                Ok(_) => {}
                Err(e) => tracing::error!("Ingestor error: {}", e),
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        }
    }

    async fn poll(&mut self) -> Result<()> {
        // Get last cursor from DB
        let cursor = events::get_cursor(&self.pool, "horizon").await?;

        let payments = self.horizon
            .get_payments(&self.wallet_public_key, cursor.as_deref(), 50)
            .await?;

        for payment in &payments._embedded.records {
            let dedupe_key = format!("horizon:{}", payment.id);
            let occurred_at = chrono::DateTime::parse_from_rfc3339(&payment.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());

            let payload = serde_json::json!({
                "id": payment.id,
                "type": payment.kind,
                "from": payment.from,
                "to": payment.to,
                "amount": payment.amount,
                "asset_code": payment.asset_code,
                "asset_type": payment.asset_type,
                "tx_hash": payment.transaction_hash,
            });

            // Idempotent insert
            if let Some(event) = events::insert(
                &self.pool,
                "horizon",
                &payment.id,
                &dedupe_key,
                "payment.received",
                &payload,
                occurred_at,
            ).await? {
                tracing::info!("Ingested event: {}", event.id);

                // Push to evaluator queue
                let msg = EventQueueMessage {
                    event_id: event.id,
                    wallet_id: Uuid::nil(), // resolved by evaluator
                    topic: "payment.received".to_string(),
                    payload,
                };
                publish(&mut self.redis, STREAM_EVENTS, &msg).await?;
            }

            // Save cursor
            events::save_cursor(&self.pool, "horizon", &payment.id).await?;
        }

        Ok(())
    }
}
