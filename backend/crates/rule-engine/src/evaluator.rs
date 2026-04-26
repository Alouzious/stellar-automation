use anyhow::Result;
use serde_json::Value;

pub struct RuleEvaluator;

impl RuleEvaluator {
    pub fn new() -> Self {
        Self
    }

    /// Check if a condition matches the given event payload
    pub fn evaluate(&self, condition: &Value, event_payload: &Value) -> Result<bool> {
        let op = condition["op"].as_str().unwrap_or("");
        let left_key = condition["left"].as_str().unwrap_or("");
        let right = &condition["right"];

        let left_value = self.resolve(left_key, event_payload);

        match op {
            "gt" => Ok(self.compare_f64(&left_value, right, |a, b| a > b)),
            "lt" => Ok(self.compare_f64(&left_value, right, |a, b| a < b)),
            "gte" => Ok(self.compare_f64(&left_value, right, |a, b| a >= b)),
            "lte" => Ok(self.compare_f64(&left_value, right, |a, b| a <= b)),
            "eq" => Ok(left_value == *right),
            "neq" => Ok(left_value != *right),
            "and" => {
                let conditions = condition["conditions"].as_array()
                    .ok_or_else(|| anyhow::anyhow!("and requires conditions array"))?;
                for c in conditions {
                    if !self.evaluate(c, event_payload)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            "or" => {
                let conditions = condition["conditions"].as_array()
                    .ok_or_else(|| anyhow::anyhow!("or requires conditions array"))?;
                for c in conditions {
                    if self.evaluate(c, event_payload)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            _ => {
                tracing::warn!("Unknown operator: {}", op);
                Ok(false)
            }
        }
    }

    fn resolve(&self, key: &str, payload: &Value) -> Value {
        // Support dot notation: "payment.amount"
        let parts: Vec<&str> = key.split('.').collect();
        let mut current = payload;
        for part in &parts {
            current = &current[part];
        }
        current.clone()
    }

    fn compare_f64<F>(&self, left: &Value, right: &Value, cmp: F) -> bool
    where
        F: Fn(f64, f64) -> bool,
    {
        let l = left.as_f64().or_else(|| {
            left.as_str().and_then(|s| s.parse::<f64>().ok())
        });
        let r = right.as_f64().or_else(|| {
            right.as_str().and_then(|s| s.parse::<f64>().ok())
        });
        match (l, r) {
            (Some(a), Some(b)) => cmp(a, b),
            _ => false,
        }
    }
}

impl Default for RuleEvaluator {
    fn default() -> Self {
        Self::new()
    }
}
