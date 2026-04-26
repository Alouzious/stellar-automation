use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Clone)]
pub struct RpcClient {
    rpc_url: String,
    http: Client,
}

#[derive(Debug, Deserialize)]
pub struct SimulateResponse {
    pub error: Option<String>,
    pub results: Option<Vec<SimulateResult>>,
    pub cost: Option<SimulateCost>,
    pub min_resource_fee: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SimulateResult {
    pub auth: Option<Vec<String>>,
    pub xdr: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SimulateCost {
    pub cpu_insns: String,
    pub mem_bytes: String,
}

#[derive(Debug, Deserialize)]
pub struct SendTransactionResponse {
    pub hash: String,
    pub status: String,
    pub error_result_xdr: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GetTransactionResponse {
    pub status: String,
    pub result_xdr: Option<String>,
}

impl RpcClient {
    pub fn new(rpc_url: &str) -> Self {
        Self {
            rpc_url: rpc_url.to_string(),
            http: Client::new(),
        }
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params
        });
        let resp = self
            .http
            .post(&self.rpc_url)
            .json(&body)
            .send()
            .await?
            .json::<Value>()
            .await?;
        Ok(resp)
    }

    pub async fn simulate_transaction(&self, tx_xdr: &str) -> Result<SimulateResponse> {
        let params = json!({ "transaction": tx_xdr });
        let resp = self.call("simulateTransaction", params).await?;
        let result = serde_json::from_value(resp["result"].clone())?;
        Ok(result)
    }

    pub async fn send_transaction(&self, tx_xdr: &str) -> Result<SendTransactionResponse> {
        let params = json!({ "transaction": tx_xdr });
        let resp = self.call("sendTransaction", params).await?;
        let result = serde_json::from_value(resp["result"].clone())?;
        Ok(result)
    }

    pub async fn get_transaction(&self, hash: &str) -> Result<GetTransactionResponse> {
        let params = json!({ "hash": hash });
        let resp = self.call("getTransaction", params).await?;
        let result = serde_json::from_value(resp["result"].clone())?;
        Ok(result)
    }

    pub async fn get_events(
        &self,
        start_ledger: u32,
        filters: Vec<Value>,
    ) -> Result<Value> {
        let params = json!({
            "startLedger": start_ledger,
            "filters": filters,
            "pagination": { "limit": 100 }
        });
        let resp = self.call("getEvents", params).await?;
        Ok(resp["result"].clone())
    }
}
