use anyhow::Result;
use sqlx::PgPool;
use redis::aio::MultiplexedConnection;
use db::queries::executions;
use queue::{
    STREAM_EXECUTIONS, GROUP_EXECUTOR,
    read_group, ack,
};
use types::ExecutionQueueMessage;
use uuid::Uuid;

pub struct ExecutorWorker {
    pool: PgPool,
    redis: MultiplexedConnection,
}

impl ExecutorWorker {
    pub fn new(pool: PgPool, redis: MultiplexedConnection) -> Self {
        Self { pool, redis }
    }

    pub async fn run(&mut self) -> Result<()> {
        tracing::info!("Executor worker started");
        let consumer = format!("executor-{}", Uuid::new_v4());

        loop {
            match self.process_batch(&consumer).await {
                Ok(_) => {}
                Err(e) => tracing::error!("Executor error: {}", e),
            }
        }
    }

    async fn process_batch(&mut self, consumer: &str) -> Result<()> {
        let messages: Vec<(String, ExecutionQueueMessage)> = read_group(
            &mut self.redis,
            STREAM_EXECUTIONS,
            GROUP_EXECUTOR,
            consumer,
            5,
        ).await?;

        for (msg_id, exec_msg) in messages {
            match self.execute(&exec_msg).await {
                Ok(_) => {
                    ack(&mut self.redis, STREAM_EXECUTIONS, GROUP_EXECUTOR, &msg_id).await?;
                }
                Err(e) => {
                    tracing::error!("Execution {} failed: {}", exec_msg.execution_id, e);
                    executions::update_status(
                        &self.pool,
                        exec_msg.execution_id,
                        "failed",
                        None,
                        Some("EXECUTION_ERROR"),
                        Some(&e.to_string()),
                    ).await?;
                    ack(&mut self.redis, STREAM_EXECUTIONS, GROUP_EXECUTOR, &msg_id).await?;
                }
            }
        }
        Ok(())
    }

    async fn execute(&mut self, msg: &ExecutionQueueMessage) -> Result<()> {
        tracing::info!("Executing rule {} (execution {})", msg.rule_id, msg.execution_id);

        // Mark as simulating
        executions::update_status(
            &self.pool,
            msg.execution_id,
            "simulating",
            None,
            None,
            None,
        ).await?;

        // TODO: Step 1 — simulate transaction via RPC
        // TODO: Step 2 — capture required auth + min fee
        // TODO: Step 3 — sign and submit
        // TODO: Step 4 — wait for confirmation

        // For now mark success (will be replaced with real Stellar calls)
        executions::update_status(
            &self.pool,
            msg.execution_id,
            "success",
            Some("placeholder_tx_hash"),
            None,
            None,
        ).await?;

        tracing::info!("Execution {} completed", msg.execution_id);
        Ok(())
    }
}
