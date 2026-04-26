use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionPlan {
    pub action_type: ActionType,
    pub params: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionType {
    TopupFromIncome,
    SplitTransfer,
    TreasurySweep,
    ScheduledPayout,
    ContractCall,
}

pub struct ActionPlanner;

impl ActionPlanner {
    pub fn new() -> Self {
        Self
    }

    pub fn plan(&self, action: &Value, event_payload: &Value) -> Result<ExecutionPlan> {
        let action_type_str = action["type"].as_str()
            .ok_or_else(|| anyhow::anyhow!("action.type is required"))?;

        let action_type = match action_type_str {
            "topup.from_income" => ActionType::TopupFromIncome,
            "split.transfer" => ActionType::SplitTransfer,
            "treasury.sweep" => ActionType::TreasurySweep,
            "scheduled.payout" => ActionType::ScheduledPayout,
            "contract.call" => ActionType::ContractCall,
            _ => return Err(anyhow::anyhow!("Unknown action type: {}", action_type_str)),
        };

        // Merge action config with event context
        let mut params = action.clone();
        params["event"] = event_payload.clone();

        Ok(ExecutionPlan { action_type, params })
    }
}

impl Default for ActionPlanner {
    fn default() -> Self {
        Self::new()
    }
}
