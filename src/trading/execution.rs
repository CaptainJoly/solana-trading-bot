use anyhow::{anyhow, Result};
use reqwest::Client as HttpClient;
use serde::{Deserialize, Serialize};
use solana_sdk::instruction::Instruction;
use std::str::FromStr;

use crate::solana::client::SolanaClient;
use super::market::{MarketService, QuoteResponse};
use super::strategy::{TradeAction, TradeSignal};

// Jupiter swap request and response structures
#[derive(Serialize)]
pub struct SwapRequest {
    pub user_public_key: String,
    pub quote_response: QuoteResponse,
}

#[derive(Deserialize)]
pub struct SwapResponse {
    pub swap_transaction: String,
}

pub struct TradingExecutor {
    solana_client: SolanaClient,
    market_service: MarketService,
    http_client: HttpClient,
    jupiter_api_url: String,
    base_token: String,
    slippage_bps: u32,
    // Trading limits
    max_trade_amount_usd: f64,
    min_trade_amount_usd: f64,
}

impl TradingExecutor {
    pub fn new(
        solana_client: SolanaClient,
        market_service: MarketService,
        jupiter_api_url: String,
        base_token: String,
        slippage_bps: u32,
        max_trade_amount_usd: f64,
        min_trade_amount_usd: f64,
    ) -> Self {
        let http_client = HttpClient::new();
        
        Self {
            solana_client,
            market_service,
            http_client,
            jupiter_api_url,
            base_token,
            slippage_bps,
            max_trade_amount_usd,
            min_trade_amount_usd,
        }
    }

    pub async fn execute_trade(&self, signal: TradeSignal) -> Result<Option<String>> {
        match signal.action {
            TradeAction::Buy => self.execute_buy(signal).await,
            TradeAction::Sell => self.execute_sell(signal).await,
            TradeAction::Hold => Ok(None),
        }
    }

    async fn execute_buy(&self, signal: TradeSignal) -> Result<Option<String>> {
        let target_token = signal.token_address;
        
        // Calculate amount to buy (using a portion of available base token)
        let base_token_balance = self.solana_client.get_token_balance(&self.base_token)?;
        if base_token_balance == 0 {
            return Ok(None); // No funds to buy
        }
        
        // Determine trade amount (50% of available balance for example)
        let trade_amount = base_token_balance / 2;
        
        // Get quote from Jupiter
        let quote = self.market_service.get_swap_quote(
            &self.base_token,
            &target_token,
            trade_amount,
            self.slippage_bps,
        ).await?;
        
        // Execute the swap
        let swap_txid = self.execute_jupiter_swap(quote).await?;
        
        println!("Executed BUY trade: {} -> {}, tx: {}", 
            self.base_token, target_token, swap_txid);
            
        Ok(Some(swap_txid))
    }

    async fn execute_sell(&self, signal: TradeSignal) -> Result<Option<String>> {
        let target_token = signal.token_address;
        
        // Get token balance
        let token_balance = self.solana_client.get_token_balance(&target_token)?;
        if token_balance == 0 {
            return Ok(None); // No tokens to sell
        }
        
        // Get quote from Jupiter (sell all tokens)
        let quote = self.market_service.get_swap_quote(
            &target_token,
            &self.base_token,
            token_balance,
            self.slippage_bps,
        ).await?;
        
        // Execute the swap
        let swap_txid = self.execute_jupiter_swap(quote).await?;
        
        println!("Executed SELL trade: {} -> {}, tx: {}", 
            target_token, self.base_token, swap_txid);
            
        Ok(Some(swap_txid))
    }

    async fn execute_jupiter_swap(&self, quote: QuoteResponse) -> Result<String> {
        // Ensure token accounts exist
        self.solana_client.get_or_create_token_account(&quote.input_mint)?;
        self.solana_client.get_or_create_token_account(&quote.output_mint)?;
        
        // Get swap transaction from Jupiter API
        let url = format!("{}/v6/swap", self.jupiter_api_url);
        
        let request = SwapRequest {
            user_public_key: self.solana_client.keypair.pubkey().to_string(),
            quote_response: quote,
        };

        let response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .json::<SwapResponse>()
            .await?;
            
        // Decode the transaction
        let serialized_tx = bs58::decode(&response.swap_transaction)
            .into_vec()
            .map_err(|_| anyhow!("Failed to decode transaction"))?;
            
        let tx = bincode::deserialize(&serialized_tx)
            .map_err(|_| anyhow!("Failed to deserialize transaction"))?;
            
        // Sign and send the transaction
        let signature = self.solana_client.rpc_client.send_and_confirm_transaction(&tx)?;
        
        Ok(signature.to_string())
    }
}