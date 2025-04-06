use anyhow::Result;
use reqwest::Client as HttpClient;
use serde::{Deserialize, Serialize};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// Jupiter API response structures
#[derive(Deserialize, Debug)]
pub struct TokenInfo {
    pub address: String,
    pub symbol: String,
    pub decimals: u8,
    pub price_usd: Option<f64>,
}

#[derive(Deserialize, Debug)]
pub struct QuoteResponse {
    pub input_mint: String,
    pub output_mint: String,
    pub in_amount: String,
    pub out_amount: String,
    pub price_impact_pct: f64,
    pub market_infos: Vec<MarketInfo>,
    pub other_amount_threshold: String,
    pub swap_mode: String,
}

#[derive(Deserialize, Debug)]
pub struct MarketInfo {
    pub id: String,
    pub label: String,
    pub input_mint: String,
    pub output_mint: String,
    pub not_enough_liquidity: bool,
    pub in_amount: String,
    pub out_amount: String,
    pub price_impact_pct: f64,
    pub lp_fee: LpFee,
}

#[derive(Deserialize, Debug)]
pub struct LpFee {
    pub amount: String,
    pub mint: String,
    pub pct: f64,
}

#[derive(Serialize)]
pub struct QuoteRequest {
    pub input_mint: String,
    pub output_mint: String,
    pub amount: String,
    pub slippage_bps: u32,
}

pub struct MarketService {
    http_client: HttpClient,
    jupiter_api_url: String,
}

impl MarketService {
    pub fn new(jupiter_api_url: String) -> Self {
        let http_client = HttpClient::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            http_client,
            jupiter_api_url,
        }
    }

    pub async fn get_token_price(&self, token_mint: &str) -> Result<Option<f64>> {
        let url = format!("{}/v4/tokens", self.jupiter_api_url);
        
        let response = self.http_client
            .get(&url)
            .send()
            .await?
            .json::<Vec<TokenInfo>>()
            .await?;
            
        let token = response.iter().find(|t| t.address == token_mint);
        
        Ok(token.and_then(|t| t.price_usd))
    }

    pub async fn get_swap_quote(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount: u64,
        slippage_bps: u32,
    ) -> Result<QuoteResponse> {
        let url = format!("{}/v6/quote", self.jupiter_api_url);
        
        let request = QuoteRequest {
            input_mint: input_mint.to_string(),
            output_mint: output_mint.to_string(),
            amount: amount.to_string(),
            slippage_bps,
        };

        let response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .json::<QuoteResponse>()
            .await?;
            
        Ok(response)
    }
}