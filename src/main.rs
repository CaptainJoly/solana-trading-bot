mod config;
mod solana;
mod trading;

use anyhow::Result;
use std::time::Duration;
use tokio::time;

use config::Config;
use solana::client::SolanaClient;
use trading::market::MarketService;
use trading::strategy::SimpleTradingStrategy;
use trading::execution::TradingExecutor;

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration
    let config = Config::from_env()?;
    
    // Initialize Solana client
    let solana_client = SolanaClient::new(&config.rpc_url, &config.private_key)?;
    println!("Connected to Solana with wallet: {}", solana_client.keypair.pubkey());
    
    // Initialize market service
    let market_service = MarketService::new(config.jupiter_api_url.clone());
    
    // Initialize trading strategy
    let mut strategy = SimpleTradingStrategy::new(
        MarketService::new(config.jupiter_api_url.clone()),
        config.target_token.clone(),
        config.base_token.clone(),
        config.buy_threshold,
        config.sell_threshold,
        config.check_interval_seconds,
    );
    
    // Initialize trading executor
    let executor = TradingExecutor::new(
        solana_client,
        MarketService::new(config.jupiter_api_url.clone()),
        config.jupiter_api_url,
        config.base_token.clone(),
        config.slippage_bps,
        config.max_trade_amount_usd,
        config.min_trade_amount_usd,
    );
    
    println!("Solana trading bot started!");
    println!("Target token: {}", config.target_token);
    println!("Base token: {}", config.base_token);
    println!("Buy threshold: {}%, Sell threshold: {}%", config.buy_threshold, config.sell_threshold);
    
    // Main trading loop
    loop {
        match strategy.generate_signal().await {
            Ok(signal) => {
                match &signal.action {
                    trading::strategy::TradeAction::Buy => {
                        println!("BUY signal generated for {} at price: {:?}", 
                            signal.token_address, signal.price);
                        
                        // Execute the trade
                        match executor.execute_trade(signal).await {
                            Ok(Some(tx_id)) => println!("Trade executed successfully: {}", tx_id),
                            Ok(None) => println!("No trade executed"),
                            Err(e) => println!("Error executing trade: {}", e),
                        }
                    },
                    trading::strategy::TradeAction::Sell => {
                        println!("SELL signal generated for {} at price: {:?}", 
                            signal.token_address, signal.price);
                        
                        // Execute the trade
                        match executor.execute_trade(signal).await {
                            Ok(Some(tx_id)) => println!("Trade executed successfully: {}", tx_id),
                            Ok(None) => println!("No trade executed"),
                            Err(e) => println!("Error executing trade: {}", e),
                        }
                    },
                    trading::strategy::TradeAction::Hold => {
                        if let Some(price) = signal.price {
                            println!("Holding {} at current price: {:.6}", signal.token_address, price);
                        } else {
                            println!("Holding {}, price unknown", signal.token_address);
                        }
                    },
                }
            },
            Err(e) => {
                println!("Error generating trading signal: {}", e);
            }
        }
        
        // Wait before the next iteration
        time::sleep(Duration::from_secs(10)).await;
    }
}