use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── Wallet ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wallet {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub public_key: String,
    pub kind: WalletKind,
    pub network: Network,
    pub status: WalletStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WalletKind {
    Primary,
    Automation,
    ContractAccount,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WalletStatus {
    Active,
    Paused,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Network {
    Testnet,
    Mainnet,
}

// ── Rule ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub wallet_id: Uuid,
    pub name: String,
    pub trigger_type: TriggerType,
    pub condition: serde_json::Value,
    pub action: serde_json::Value,
    pub priority: i32,
    pub cooldown_secs: i32,
    pub status: RuleStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TriggerType {
    BalanceLow,
    PaymentReceived,
    Schedule,
    ContractEvent,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RuleStatus {
    Active,
    Paused,
    Disabled,
}

// ── Execution ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Execution {
    pub id: Uuid,
    pub rule_id: Uuid,
    pub event_id: Option<Uuid>,
    pub idempotency_key: String,
    pub status: ExecutionStatus,
    pub simulation: Option<serde_json::Value>,
    pub tx_hash: Option<String>,
    pub fee_xlm: Option<f64>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Pending,
    Simulating,
    Submitted,
    Success,
    Failed,
}

// ── Event ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestedEvent {
    pub id: Uuid,
    pub source: EventSource,
    pub foreign_id: String,
    pub dedupe_key: String,
    pub topic: String,
    pub payload: serde_json::Value,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EventSource {
    Horizon,
    Rpc,
}

// ── Queue Messages ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventQueueMessage {
    pub event_id: Uuid,
    pub wallet_id: Uuid,
    pub topic: String,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionQueueMessage {
    pub execution_id: Uuid,
    pub rule_id: Uuid,
    pub event_id: Option<Uuid>,
    pub attempt: u32,
}
