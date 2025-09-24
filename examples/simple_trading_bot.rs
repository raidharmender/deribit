use deribit_fix_trading::*;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_logging_with_level("info")?;
    
    let config = DeribitConfig::for_testnet(
        std::env::var("DERIBIT_API_KEY")?,
        std::env::var("DERIBIT_API_SECRET")?
    );
    
    let mut client = DeribitFixClient::new(config);
    client.connect_trading().await?;
    client.connect_market_data().await?;
    
    // Subscribe to market data
    let market_data_req = MarketDataRequest::subscribe("BTC-PERPETUAL", 5);
    client.subscribe_market_data(market_data_req).await?;
    
    // Simple trading logic
    for _ in 0..10 {
        if let Ok(Some(update)) = client.listen_for_market_data_updates().await {
            if let Some(current_price) = update.bid_price {
                let order_price = current_price - 100.0;
                let order_req = OrderRequest::limit_buy(
                    "BTC-PERPETUAL",
                    0.001,
                    order_price,
                    &utils::generate_client_order_id("bot")
                );
                
                if let Ok(response) = client.place_order(order_req).await {
                    println!("Order placed: {:?}", response);
                }
            }
        }
        sleep(Duration::from_secs(5)).await;
    }
    
    client.disconnect_trading().await?;
    client.disconnect_market_data().await?;
    Ok(())
}