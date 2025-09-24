# Deribit FIX 4.4 Trading Client

A comprehensive Rust library for connecting to Deribit's FIX 4.4 interface for cryptocurrency trading and market data.

## Features

- **FIX 4.4 Protocol Support**: Full implementation of FIX 4.4 message parsing and serialization
- **Deribit Integration**: Specialized client for Deribit's FIX endpoints
- **Trading Operations**: Place, modify, and cancel orders
- **Market Data**: Real-time market data subscription and order book snapshots
- **Async/Await Support**: Built on Tokio for high-performance async operations
- **TLS Security**: Secure connections using RustLS
- **Comprehensive Error Handling**: Detailed error types and handling
- **Logging**: Built-in tracing support for debugging and monitoring

## Deribit FIX Endpoints

### Testnet
- **Trading**: `fix-test.deribit.com:9880`
- **Market Data**: `fix-test.deribit.com:9881`

### Mainnet
- **Trading**: `fix.deribit.com:9880`
- **Market Data**: `fix.deribit.com:9881`

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
deribit-fix-trading = "0.1.0"
```

Or clone this repository and add it as a local dependency:

```toml
[dependencies]
deribit-fix-trading = { path = "./deribit-fix-trading" }
```

## Quick Start

### 1. Get Deribit API Credentials

1. Sign up at [Deribit](https://www.deribit.com/)
2. Generate API credentials in your account settings
3. For testing, use the testnet environment

### 2. Basic Usage

```rust
use deribit_fix_trading::{
    DeribitConfig, DeribitFixClient, OrderRequest, OrderSide, OrderType, TimeInForce,
    MarketDataRequest, SubscriptionType, UpdateType, init_logging_with_level, utils
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    init_logging_with_level("info")?;
    
    // Create configuration
    let config = DeribitConfig::for_testnet(
        "your_api_key".to_string(),
        "your_api_secret".to_string()
    );
    
    let mut client = DeribitFixClient::new(config);
    
    // Connect to trading session
    client.connect_trading().await?;
    
    // Place a limit order
    let order_req = OrderRequest::limit_buy(
        "BTC-PERPETUAL",
        0.001,
        50000.0,
        &utils::generate_client_order_id("test")
    );
    
    let response = client.place_order(order_req).await?;
    println!("Order placed: {:?}", response);
    
    // Disconnect
    client.disconnect_trading().await?;
    
    Ok(())
}
```

### 3. Environment Variables

Set your API credentials as environment variables:

```bash
export DERIBIT_API_KEY="your_api_key"
export DERIBIT_API_SECRET="your_api_secret"
export DERIBIT_TESTNET="true"  # or "false" for mainnet
```

## Configuration

### From Environment Variables

```rust
let config = DeribitConfig::from_env()?;
```

### From Configuration File

```rust
let config = DeribitConfig::from_file("config.json")?;
```

Example `config.json`:

```json
{
  "api_key": "your_api_key_here",
  "api_secret": "your_api_secret_here",
  "testnet": true,
  "trading_host": "fix-test.deribit.com",
  "trading_port": 9880,
  "market_data_host": "fix-test.deribit.com",
  "market_data_port": 9881,
  "sender_comp_id": "CLIENT",
  "target_comp_id": "DERIBIT"
}
```

## Trading Operations

### Place Orders

```rust
// Market order
let market_order = OrderRequest::market_buy(
    "BTC-PERPETUAL",
    0.001,
    &utils::generate_client_order_id("market")
);

// Limit order
let limit_order = OrderRequest::limit_buy(
    "BTC-PERPETUAL",
    0.001,
    50000.0,
    &utils::generate_client_order_id("limit")
);

// Stop loss order
let stop_order = OrderRequest::stop_loss(
    "BTC-PERPETUAL",
    0.001,
    45000.0,
    OrderSide::Sell,
    &utils::generate_client_order_id("stop")
);

let response = client.place_order(order).await?;
```

### Modify Orders

```rust
let modify_req = OrderModifyRequest {
    order_id: "existing_order_id".to_string(),
    client_order_id: "existing_client_order_id".to_string(),
    new_quantity: Some(0.002),
    new_price: Some(51000.0),
    new_stop_price: None,
    new_time_in_force: None,
};

let response = client.modify_order(modify_req).await?;
```

### Cancel Orders

```rust
let cancel_req = OrderCancelRequest {
    order_id: "order_id".to_string(),
    client_order_id: "client_order_id".to_string(),
    symbol: "BTC-PERPETUAL".to_string(),
    side: OrderSide::Buy,
};

let response = client.cancel_order(cancel_req).await?;
```

## Market Data

### Get Market Data Snapshot

```rust
let snapshot = client.get_market_data_snapshot("BTC-PERPETUAL").await?;
println!("Bid: {:?}, Ask: {:?}", snapshot.bid_price, snapshot.ask_price);
```

### Subscribe to Market Data

```rust
let request = MarketDataRequest::subscribe("BTC-PERPETUAL", 5);
client.subscribe_market_data(request).await?;

// Listen for updates
for _ in 0..10 {
    if let Ok(Some(update)) = client.listen_for_market_data_updates().await {
        println!("Market update: {:?}", update);
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
}

client.unsubscribe_market_data("BTC-PERPETUAL").await?;
```

### Get Order Book Snapshot

```rust
let order_book = client.get_order_book_snapshot("BTC-PERPETUAL", 10).await?;
println!("Bids: {:?}", order_book.bids);
println!("Asks: {:?}", order_book.asks);
```

## Command Line Interface

The project includes a CLI tool for testing and demonstration:

```bash
# Place a market order
cargo run --bin example -- trade market BTC-PERPETUAL buy 0.001

# Place a limit order
cargo run --bin example -- trade limit BTC-PERPETUAL buy 0.001 50000.0

# Get market data snapshot
cargo run --bin example -- market-data snapshot BTC-PERPETUAL

# Subscribe to market data
cargo run --bin example -- market-data subscribe BTC-PERPETUAL --depth 5

# Run trading bot example
cargo run --bin example -- bot --symbol BTC-PERPETUAL --duration 60
```

## Examples

### Simple Trading Bot

```rust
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
```

## FIX Message Types Supported

- **A** - Logon
- **D** - New Order Single
- **F** - Order Cancel Request
- **G** - Order Cancel/Replace Request
- **8** - Execution Report
- **0** - Heartbeat
- **V** - Market Data Request
- **W** - Market Data Snapshot
- **X** - Market Data Incremental Refresh

## Error Handling

The library provides comprehensive error handling:

```rust
use deribit_fix_trading::DeribitError;

match client.place_order(order_req).await {
    Ok(response) => println!("Order placed: {:?}", response),
    Err(DeribitError::TradingError(msg)) => eprintln!("Trading error: {}", msg),
    Err(DeribitError::ConnectionError(msg)) => eprintln!("Connection error: {}", msg),
    Err(DeribitError::AuthenticationError(msg)) => eprintln!("Auth error: {}", msg),
    Err(e) => eprintln!("Other error: {}", e),
}
```

## Logging

The library uses the `tracing` crate for logging. Initialize logging with:

```rust
use deribit_fix_trading::init_logging_with_level;

// Initialize with specific level
init_logging_with_level("debug")?;

// Or use environment variable RUST_LOG
init_logging()?;
```

## Testing

Run the test suite:

```bash
cargo test
```

Run with logging:

```bash
RUST_LOG=debug cargo test
```

## Building

Build the project:

```bash
cargo build
```

Build with optimizations:

```bash
cargo build --release
```

## Dependencies

- **tokio**: Async runtime
- **rustls**: TLS implementation
- **serde**: Serialization
- **chrono**: Date/time handling
- **uuid**: Unique ID generation
- **tracing**: Logging
- **anyhow**: Error handling
- **clap**: Command line interface

## Security Considerations

- Always use TLS connections (enabled by default)
- Store API credentials securely (environment variables or encrypted config files)
- Use testnet for development and testing
- Implement proper error handling and logging
- Monitor your API usage and rate limits

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## Misc
1. Get API Credentials: Sign up at Deribit and generate API keys
2. Configure Environment: Set DERIBIT_API_KEY and DERIBIT_API_SECRET
3. Test on Testnet: Use DERIBIT_TESTNET=true for safe testing
4. Run Examples: Try the CLI tool and simple example


## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Support

For issues and questions:

1. Check the [Deribit FIX API documentation](https://docs.deribit.com/#fix-api)
2. Review the examples in the `examples/` directory
3. Open an issue on GitHub

## Disclaimer

This software is for educational and development purposes. Use at your own risk. Always test thoroughly on testnet before using on mainnet. The authors are not responsible for any financial losses.
