use anyhow::Result;
use redis::aio::MultiplexedConnection;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

pub const STREAM_EVENTS: &str = "stream:events";
pub const STREAM_EXECUTIONS: &str = "stream:executions";
pub const STREAM_NOTIFICATIONS: &str = "stream:notifications";
pub const ZSET_DELAYED: &str = "zset:delayed_jobs";

pub const GROUP_EVALUATOR: &str = "evaluator-group";
pub const GROUP_EXECUTOR: &str = "executor-group";
pub const GROUP_NOTIFIER: &str = "notifier-group";

pub async fn connect(redis_url: &str) -> Result<MultiplexedConnection> {
    let client = redis::Client::open(redis_url)?;
    let conn = client.get_multiplexed_async_connection().await?;
    tracing::info!("Connected to Redis");
    Ok(conn)
}

pub async fn publish<T: Serialize>(
    conn: &mut MultiplexedConnection,
    stream: &str,
    payload: &T,
) -> Result<()> {
    let json = serde_json::to_string(payload)?;
    let _: redis::Value = conn
        .xadd(stream, "*", &[("payload", json)])
        .await?;
    Ok(())
}

pub async fn ensure_groups(conn: &mut MultiplexedConnection) -> Result<()> {
    let streams = vec![
        (STREAM_EVENTS, GROUP_EVALUATOR),
        (STREAM_EXECUTIONS, GROUP_EXECUTOR),
        (STREAM_NOTIFICATIONS, GROUP_NOTIFIER),
    ];

    for (stream, group) in streams {
        let result: redis::RedisResult<redis::Value> = conn
            .xgroup_create_mkstream(stream, group, "$")
            .await;

        match result {
            Ok(_) => tracing::info!("Created consumer group {} on {}", group, stream),
            Err(e) if e.to_string().contains("BUSYGROUP") => {
                tracing::debug!("Group {} already exists on {}", group, stream);
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

pub async fn read_group<T: for<'de> Deserialize<'de>>(
    conn: &mut MultiplexedConnection,
    stream: &str,
    group: &str,
    consumer: &str,
    count: usize,
) -> Result<Vec<(String, T)>> {
    let opts = redis::streams::StreamReadOptions::default()
        .group(group, consumer)
        .count(count)
        .block(5000);

    let results: redis::streams::StreamReadReply = match conn
        .xread_options(&[stream], &[">"], &opts)
        .await
    {
        Ok(r) => r,
        Err(_) => return Ok(vec![]),
    };

    let mut messages = Vec::new();
    for stream_key in results.keys {
        for entry in stream_key.ids {
            if let Some(payload_val) = entry.map.get("payload") {
                let json = match payload_val {
                    redis::Value::Data(b) => String::from_utf8_lossy(b).to_string(),
                    redis::Value::Status(s) => s.clone(),
                    _ => continue,
                };
                if let Ok(msg) = serde_json::from_str::<T>(&json) {
                    messages.push((entry.id, msg));
                }
            }
        }
    }
    Ok(messages)
}

pub async fn ack(
    conn: &mut MultiplexedConnection,
    stream: &str,
    group: &str,
    id: &str,
) -> Result<()> {
    let _: redis::Value = conn.xack(stream, group, &[id]).await?;
    Ok(())
}
