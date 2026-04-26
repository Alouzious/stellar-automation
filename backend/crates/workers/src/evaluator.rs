use anyhow::Result;
use sqlx::PgPool;
use redis::aio::MultiplexedConnection;
use db::queries::{rules, executions};
use queue::{
    STREAM_EVENTS, STREAM_EXECUTIONS,
    GROUP_EVALUATOR, read_group, ack, publish,
};
use types::{EventQueueMessage, ExecutionQueueMessage};
use rule_engine::RuleEvaluator;
use uuid::Uuid;

pub struct EvaluatorWorker {
    pool: PgPool,
    redis: MultiplexedConnection,
    evaluator: RuleEvaluator,
}

impl EvaluatorWorker {
    pub fn new(pool: PgPool, redis: MultiplexedConnection) -> Self {
        Self {
            pool,
            redis,
            evaluator: RuleEvaluator::new(),
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        tracing::info!("Evaluator worker started");
        let consumer = format!("evaluator-{}", Uuid::new_v4());

        loop {
            match self.process_batch(&consumer).await {
                Ok(_) => {}
                Err(e) => tracing::error!("Evaluator error: {}", e),
            }
        }
    }

    async fn process_batch(&mut self, consumer: &str) -> Result<()> {
        let messages: Vec<(String, EventQueueMessage)> = read_group(
            &mut self.redis,
            STREAM_EVENTS,
            GROUP_EVALUATOR,
            consumer,
            10,
        ).await?;

        for (msg_id, event_msg) in messages {
            match self.evaluate_event(&event_msg).await {
                Ok(_) => {
                    ack(&mut self.redis, STREAM_EVENTS, GROUP_EVALUATOR, &msg_id).await?;
                }
                Err(e) => {
                    tracing::error!("Failed to evaluate event {}: {}", event_msg.event_id, e);
                }
            }
        }
        Ok(())
    }

    async fn evaluate_event(&mut self, msg: &EventQueueMessage) -> Result<()> {
        let active_rules = rules::find_active_by_trigger(&self.pool, &msg.topic).await?;

        for rule in active_rules {
            let matches = self.evaluator.evaluate(&rule.condition_jsonb, &msg.payload)?;
            if !matches {
                continue;
            }

            let idempotency_key = format!("rule:{}:event:{}", rule.id, msg.event_id);

            if executions::exists_by_idempotency_key(&self.pool, &idempotency_key).await? {
                tracing::debug!("Skipping duplicate: {}", idempotency_key);
                continue;
            }

            let execution = executions::create(
                &self.pool,
                rule.id,
                Some(msg.event_id),
                &idempotency_key,
            ).await?;

            tracing::info!("Queuing execution {} for rule {}", execution.id, rule.id);

            let exec_msg = ExecutionQueueMessage {
                execution_id: execution.id,
                rule_id: rule.id,
                event_id: Some(msg.event_id),
                attempt: 1,
            };
            publish(&mut self.redis, STREAM_EXECUTIONS, &exec_msg).await?;
        }

        Ok(())
    }
}
