use anyhow::Result;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::market::MarketService;

pub struct TradeSignal {
    pub action: TradeAction,
    pub token_address: String,
    pub amount: Option<u64>,
    pub price: Option<f64>,
}

pub enum TradeAction {
    Buy,
    Sell,
    Hold,
}

pub struct SimpleTradingStrategy {
    market_service: MarketService,
    target_token: String,
    base_token: String, // Usually USDC or SOL
    buy_threshold: f64,
    sell_threshold: f64,
    last_price: Option<f64>,
    last_check_time: u64,
    check_interval: u64, // In seconds
}

impl SimpleTradingStrategy {
    pub fn new(
        market_service: MarketService,
        target_token: String,
        base_token: String,
        buy_threshold: f64,
        sell_threshold: f64,
        check_interval: u64,
    ) -> Self {
        Self {
            market_service,
            target_token,
            base_token,
            buy_threshold,
            sell_threshold,
            last_price: None,
            last_check_time: 0,
            check_interval,
        }
    }

    pub async fn generate_signal(&mut self) -> Result<TradeSignal> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Only check if enough time has passed since last check
        if current_time - self.last_check_time < self.check_interval {
            return Ok(TradeSignal {
                action: TradeAction::Hold,
                token_address: self.target_token.clone(),
                amount: None,
                price: self.last_price,
            });
        }

        // Get current price
        let current_price = match self.market_service.get_token_price(&self.target_token).await? {
            Some(price) => price,
            None => {
                return Ok(TradeSignal {
                    action: TradeAction::Hold,
                    token_address: self.target_token.clone(),
                    amount: None,
                    price: None,
                });
            }
        };

        self.last_check_time = current_time;
        self.last_price = Some(current_price);

        // Simple price movement strategy
        if let Some(last_price) = self.last_price {
            // Calculate price change percentage
            let price_change_pct = (current_price - last_price) / last_price * 100.0;

            // Generate buy/sell signals based on thresholds
            if price_change_pct <= self.buy_threshold {
                // Price dropped below buy threshold
                return Ok(TradeSignal {
                    action: TradeAction::Buy,
                    token_address: self.target_token.clone(),
                    amount: None, // Will be calculated in execution
                    price: Some(current_price),
                });
            } else if price_change_pct >= self.sell_threshold {
                // Price rose above sell threshold
                return Ok(TradeSignal {
                    action: TradeAction::Sell,
                    token_address: self.target_token.clone(),
                    amount: None, // Will be calculated in execution
                    price: Some(current_price),
                });
            }
        }

        // Default is to hold
        Ok(TradeSignal {
            action: TradeAction::Hold,
            token_address: self.target_token.clone(),
            amount: None,
            price: Some(current_price),
        })
    }
}