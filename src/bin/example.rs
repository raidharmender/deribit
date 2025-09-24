use clap::{Parser, Subcommand};
use deribit_fix_trading::{
    init_logging_with_level, utils, DeribitConfig, DeribitFixClient, MarketDataRequest,
    OrderRequest, OrderSide, OrderType, SubscriptionType, TimeInForce, UpdateType,
};
use std::time::Duration;
use tokio::time::sleep;
use tracing::{error, info, warn};

#[derive(Parser)]
#[command(name = "deribit-fix-trading")]
#[command(about = "Deribit FIX 4.4 Trading Client")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// API Key for Deribit
    #[arg(long, env = "DERIBIT_API_KEY")]
    api_key: Option<String>,

    /// API Secret for Deribit
    #[arg(long, env = "DERIBIT_API_SECRET")]
    api_secret: Option<String>,

    /// Use testnet (default: true)
    #[arg(long, default_value = "true")]
    testnet: bool,

    /// Log level
    #[arg(long, default_value = "info")]
    log_level: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Trade operations
    Trade {
        #[command(subcommand)]
        action: TradeAction,
    },
    /// Market data operations
    MarketData {
        #[command(subcommand)]
        action: MarketDataAction,
    },
    /// Example trading bot
    Bot {
        /// Symbol to trade
        #[arg(long, default_value = "BTC-PERPETUAL")]
        symbol: String,

        /// Run duration in seconds
        #[arg(long, default_value = "60")]
        duration: u64,
    },
}

#[derive(Subcommand)]
enum TradeAction {
    /// Place a market order
    Market {
        /// Symbol to trade
        symbol: String,
        /// Order side (buy/sell)
        side: String,
        /// Order quantity
        quantity: f64,
    },
    /// Place a limit order
    Limit {
        /// Symbol to trade
        symbol: String,
        /// Order side (buy/sell)
        side: String,
        /// Order quantity
        quantity: f64,
        /// Order price
        price: f64,
    },
    /// Cancel an order
    Cancel {
        /// Order ID to cancel
        order_id: String,
        /// Client order ID
        client_order_id: String,
        /// Symbol
        symbol: String,
        /// Order side (buy/sell)
        side: String,
    },
}

#[derive(Subcommand)]
enum MarketDataAction {
    /// Get market data snapshot
    Snapshot {
        /// Symbol to get data for
        symbol: String,
    },
    /// Subscribe to market data
    Subscribe {
        /// Symbol to subscribe to
        symbol: String,
        /// Market depth
        #[arg(long, default_value = "5")]
        depth: u32,
    },
    /// Get order book snapshot
    OrderBook {
        /// Symbol to get order book for
        symbol: String,
        /// Market depth
        #[arg(long, default_value = "10")]
        depth: u32,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Initialize logging
    init_logging_with_level(&cli.log_level)?;

    // Create configuration
    let config = if let (Some(api_key), Some(api_secret)) = (cli.api_key, cli.api_secret) {
        if cli.testnet {
            DeribitConfig::for_testnet(api_key, api_secret)
        } else {
            DeribitConfig::for_mainnet(api_key, api_secret)
        }
    } else {
        return Err("API key and secret must be provided via --api-key and --api-secret or environment variables".into());
    };

    match cli.command {
        Commands::Trade { action } => {
            run_trade_command(config, action).await?;
        }
        Commands::MarketData { action } => {
            run_market_data_command(config, action).await?;
        }
        Commands::Bot { symbol, duration } => {
            run_trading_bot(config, symbol, duration).await?;
        }
    }

    Ok(())
}

async fn run_trade_command(
    config: DeribitConfig,
    action: TradeAction,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = DeribitFixClient::new(config);

    // Connect to trading session
    client.connect_trading().await?;
    info!("Connected to trading session");

    match action {
        TradeAction::Market {
            symbol,
            side,
            quantity,
        } => {
            let side = match side.to_lowercase().as_str() {
                "buy" => OrderSide::Buy,
                "sell" => OrderSide::Sell,
                _ => return Err("Side must be 'buy' or 'sell'".into()),
            };

            let order_req = OrderRequest::market_buy(
                &symbol,
                quantity,
                &utils::generate_client_order_id("market"),
            );
            if side == OrderSide::Sell {
                let order_req = OrderRequest::market_sell(
                    &symbol,
                    quantity,
                    &utils::generate_client_order_id("market"),
                );
                let response = client.place_order(order_req).await?;
                info!("Market sell order placed: {:?}", response);
            } else {
                let response = client.place_order(order_req).await?;
                info!("Market buy order placed: {:?}", response);
            }
        }
        TradeAction::Limit {
            symbol,
            side,
            quantity,
            price,
        } => {
            let side = match side.to_lowercase().as_str() {
                "buy" => OrderSide::Buy,
                "sell" => OrderSide::Sell,
                _ => return Err("Side must be 'buy' or 'sell'".into()),
            };

            let order_req = if side == OrderSide::Buy {
                OrderRequest::limit_buy(
                    &symbol,
                    quantity,
                    price,
                    &utils::generate_client_order_id("limit"),
                )
            } else {
                OrderRequest::limit_sell(
                    &symbol,
                    quantity,
                    price,
                    &utils::generate_client_order_id("limit"),
                )
            };

            let response = client.place_order(order_req).await?;
            info!("Limit order placed: {:?}", response);
        }
        TradeAction::Cancel {
            order_id,
            client_order_id,
            symbol,
            side,
        } => {
            let side = match side.to_lowercase().as_str() {
                "buy" => OrderSide::Buy,
                "sell" => OrderSide::Sell,
                _ => return Err("Side must be 'buy' or 'sell'".into()),
            };

            let cancel_req = deribit_fix_trading::OrderCancelRequest {
                order_id,
                client_order_id,
                symbol,
                side,
            };

            let response = client.cancel_order(cancel_req).await?;
            info!("Order canceled: {:?}", response);
        }
    }

    // Disconnect
    client.disconnect_trading().await?;
    Ok(())
}

async fn run_market_data_command(
    config: DeribitConfig,
    action: MarketDataAction,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = DeribitFixClient::new(config);

    // Connect to market data session
    client.connect_market_data().await?;
    info!("Connected to market data session");

    match action {
        MarketDataAction::Snapshot { symbol } => {
            let snapshot = client.get_market_data_snapshot(&symbol).await?;
            info!("Market data snapshot for {}: {:?}", symbol, snapshot);
        }
        MarketDataAction::Subscribe { symbol, depth } => {
            let request = MarketDataRequest::subscribe(&symbol, depth);
            client.subscribe_market_data(request).await?;
            info!(
                "Subscribed to market data for {} with depth {}",
                symbol, depth
            );

            // Listen for updates for 30 seconds
            for i in 0..30 {
                sleep(Duration::from_secs(1)).await;
                if let Ok(Some(update)) = client.listen_for_market_data_updates().await {
                    info!("Market data update #{}: {:?}", i + 1, update);
                }
            }

            client.unsubscribe_market_data(&symbol).await?;
            info!("Unsubscribed from market data for {}", symbol);
        }
        MarketDataAction::OrderBook { symbol, depth } => {
            let order_book = client.get_order_book_snapshot(&symbol, depth).await?;
            info!(
                "Order book for {} (depth {}): {:?}",
                symbol, depth, order_book
            );
        }
    }

    // Disconnect
    client.disconnect_market_data().await?;
    Ok(())
}

async fn run_trading_bot(
    config: DeribitConfig,
    symbol: String,
    duration: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = DeribitFixClient::new(config);

    // Connect to both sessions
    client.connect_trading().await?;
    client.connect_market_data().await?;
    info!("Connected to both trading and market data sessions");

    // Subscribe to market data
    let market_data_req = MarketDataRequest::subscribe(&symbol, 5);
    client.subscribe_market_data(market_data_req).await?;
    info!("Subscribed to market data for {}", symbol);

    let start_time = std::time::Instant::now();
    let mut last_price: Option<f64> = None;
    let mut order_count = 0;

    while start_time.elapsed().as_secs() < duration {
        // Listen for market data updates
        if let Ok(Some(update)) = client.listen_for_market_data_updates().await {
            if let Some(current_price) = update.bid_price {
                info!("Current {} bid price: {}", symbol, current_price);

                // Simple trading logic: place a limit order below current price
                if last_price.is_none() || (current_price - last_price.unwrap()).abs() > 100.0 {
                    let order_price = current_price - 50.0; // $50 below current price
                    let order_req = OrderRequest::limit_buy(
                        &symbol,
                        0.001, // Small quantity for testing
                        order_price,
                        &utils::generate_client_order_id("bot"),
                    );

                    match client.place_order(order_req).await {
                        Ok(response) => {
                            order_count += 1;
                            info!("Bot placed order #{}: {:?}", order_count, response);
                        }
                        Err(e) => {
                            error!("Failed to place order: {}", e);
                        }
                    }

                    last_price = Some(current_price);
                }
            }
        }

        sleep(Duration::from_millis(100)).await;
    }

    // Unsubscribe and disconnect
    client.unsubscribe_market_data(&symbol).await?;
    client.disconnect_trading().await?;
    client.disconnect_market_data().await?;

    info!(
        "Trading bot completed. Placed {} orders in {} seconds",
        order_count, duration
    );
    Ok(())
}
