use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;

#[derive(Clone)]
pub struct HorizonClient {
    base_url: String,
    http: Client,
}

#[derive(Debug, Deserialize)]
pub struct AccountResponse {
    pub id: String,
    pub balances: Vec<Balance>,
    pub sequence: String,
}

#[derive(Debug, Deserialize)]
pub struct Balance {
    pub balance: String,
    pub asset_type: String,
    pub asset_code: Option<String>,
    pub asset_issuer: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PaymentRecord {
    pub id: String,
    pub type_i: Option<i64>,
    #[serde(rename = "type")]
    pub kind: String,
    pub created_at: String,
    pub transaction_hash: String,
    pub asset_type: Option<String>,
    pub asset_code: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub amount: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PaymentsPage {
    pub _embedded: PaymentsEmbedded,
}

#[derive(Debug, Deserialize)]
pub struct PaymentsEmbedded {
    pub records: Vec<PaymentRecord>,
}

impl HorizonClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http: Client::new(),
        }
    }

    pub async fn get_account(&self, public_key: &str) -> Result<AccountResponse> {
        let url = format!("{}/accounts/{}", self.base_url, public_key);
        let resp = self.http.get(&url).send().await?.json::<AccountResponse>().await?;
        Ok(resp)
    }

    pub async fn get_xlm_balance(&self, public_key: &str) -> Result<f64> {
        let account = self.get_account(public_key).await?;
        for balance in &account.balances {
            if balance.asset_type == "native" {
                return Ok(balance.balance.parse::<f64>().unwrap_or(0.0));
            }
        }
        Ok(0.0)
    }

    pub async fn get_payments(
        &self,
        public_key: &str,
        cursor: Option<&str>,
        limit: u32,
    ) -> Result<PaymentsPage> {
        let mut url = format!(
            "{}/accounts/{}/payments?limit={}&order=asc",
            self.base_url, public_key, limit
        );
        if let Some(c) = cursor {
            url.push_str(&format!("&cursor={}", c));
        }
        let resp = self.http.get(&url).send().await?.json::<PaymentsPage>().await?;
        Ok(resp)
    }
}
