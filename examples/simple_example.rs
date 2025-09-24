use deribit_fix_trading::{
    DeribitConfig, DeribitFixClient, OrderRequest, OrderSide, OrderType, TimeInForce,
    MarketDataRequest, SubscriptionType, UpdateType, init_logging_with_level, utils
};
use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    init_logging_with_level("info")?;
    
    // Create configuration (replace with your actual API credentials)
    let config = DeribitConfig::for_testnet(
        "your_api_key_here".to_string(),
        "your_api_secret_here".to_string()
    );
    
    let mut client = DeribitFixClient::new(config);
    
    // Connect to trading session
    info!("Connecting to Deribit trading session...");
    client.connect_trading().await?;
    info!("Connected to trading session");
    
    // Connect to market data session
    info!("Connecting to Deribit market data session...");
    client.connect_market_data().await?;
    info!("Connected to market data session");
    
    // Get market data snapshot
    let symbol = "BTC-PERPETUAL";
    info!("Getting market data snapshot for {}", symbol);
    let snapshot = client.get_market_data_snapshot(symbol).await?;
    info!("Market data snapshot: {:?}", snapshot);
    
    // Subscribe to market data updates
    let market_data_req = MarketDataRequest::subscribe(symbol, 5);
    client.subscribe_market_data(market_data_req).await?;
    info!("Subscribed to market data updates");
    
    // Listen for a few updates
    for i in 0..5 {
        sleep(Duration::from_secs(1)).await;
        if let Ok(Some(update)) = client.listen_for_market_data_updates().await {
            info!("Market data update #{}: {:?}", i + 1, update);
        }
    }
    
    // Place a small test order (limit order below current price)
    if let Some(current_price) = snapshot.bid_price {
        let order_price = current_price - 100.0; // $100 below current price
        let order_req = OrderRequest::limit_buy(
            symbol,
            0.001, // Very small quantity for testing
            order_price,
            &utils::generate_client_order_id("test")
        );
        
        info!("Placing test order at price {}", order_price);
        match client.place_order(order_req).await {
            Ok(response) => {
                info!("Order placed successfully: {:?}", response);
                
                // Cancel the order after a short delay
                sleep(Duration::from_secs(2)).await;
                let cancel_req = deribit_fix_trading::OrderCancelRequest {
                    order_id: response.order_id,
                    client_order_id: response.client_order_id,
                    symbol: symbol.to_string(),
                    side: OrderSide::Buy,
                };
                
                match client.cancel_order(cancel_req).await {
                    Ok(cancel_response) => {
                        info!("Order canceled successfully: {:?}", cancel_response);
                    },
                    Err(e) => {
                        error!("Failed to cancel order: {}", e);
                    }
                }
            },
            Err(e) => {
                error!("Failed to place order: {}", e);
            }
        }
    }
    
    // Unsubscribe from market data
    client.unsubscribe_market_data(symbol).await?;
    info!("Unsubscribed from market data");
    
    // Disconnect from both sessions
    client.disconnect_trading().await?;
    client.disconnect_market_data().await?;
    info!("Disconnected from both sessions");
    
    info!("Example completed successfully!");
    Ok(())
}
