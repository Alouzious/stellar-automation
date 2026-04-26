use anyhow::Result;
use redis::aio::MultiplexedConnection;
use queue::{STREAM_NOTIFICATIONS, GROUP_NOTIFIER, read_group, ack};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct NotificationMessage {
    pub workspace_id: Uuid,
    pub event_type: String,
    pub payload: serde_json::Value,
}

pub struct NotifierWorker {
    redis: MultiplexedConnection,
    http: reqwest::Client,
}

impl NotifierWorker {
    pub fn new(redis: MultiplexedConnection) -> Self {
        Self {
            redis,
            http: reqwest::Client::new(),
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        tracing::info!("Notifier worker started");
        let consumer = format!("notifier-{}", Uuid::new_v4());

        loop {
            match self.process_batch(&consumer).await {
                Ok(_) => {}
                Err(e) => tracing::error!("Notifier error: {}", e),
            }
        }
    }

    async fn process_batch(&mut self, consumer: &str) -> Result<()> {
        let messages: Vec<(String, NotificationMessage)> = read_group(
            &mut self.redis,
            STREAM_NOTIFICATIONS,
            GROUP_NOTIFIER,
            consumer,
            20,
        ).await?;

        for (msg_id, notif) in messages {
            match self.dispatch(&notif).await {
                Ok(_) => {
                    ack(&mut self.redis, STREAM_NOTIFICATIONS, GROUP_NOTIFIER, &msg_id).await?;
                }
                Err(e) => {
                    tracing::error!("Notification failed: {}", e);
                    ack(&mut self.redis, STREAM_NOTIFICATIONS, GROUP_NOTIFIER, &msg_id).await?;
                }
            }
        }
        Ok(())
    }

    async fn dispatch(&self, notif: &NotificationMessage) -> Result<()> {
        tracing::info!(
            "Dispatching {} for workspace {}",
            notif.event_type,
            notif.workspace_id
        );
        // TODO: look up webhooks for workspace and POST
        let _ = &self.http;
        Ok(())
    }
}
