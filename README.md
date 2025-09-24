# Deribit FIX 4.4 Trading Client

A comprehensive, production-ready Rust library for connecting to Deribit's FIX 4.4 interface for cryptocurrency trading and market data. Features advanced logging, monitoring, comprehensive testing, and enterprise-grade reliability.

## 🚀 Features

- **FIX 4.4 Protocol Support**: Full implementation of FIX 4.4 message parsing and serialization
- **Deribit Integration**: Specialized client for Deribit's FIX endpoints
- **Trading Operations**: Place, modify, and cancel orders with comprehensive error handling
- **Market Data**: Real-time market data subscription and order book snapshots
- **Async/Await Support**: Built on Tokio for high-performance async operations
- **TLS Security**: Secure connections using RustLS
- **Advanced Logging**: Structured logging with OpenTelemetry, Jaeger tracing, and metrics
- **Comprehensive Testing**: Unit tests, integration tests, property-based tests, and benchmarks
- **Production Ready**: Performance optimizations, monitoring, and observability
- **Developer Experience**: Makefile, CLI tools, examples, and extensive documentation

## 📊 Production Features

### Advanced Logging & Monitoring
- **Structured Logging**: JSON and pretty-print formats with configurable levels
- **Distributed Tracing**: OpenTelemetry integration with Jaeger support
- **Metrics Collection**: Prometheus-compatible metrics for monitoring
- **Performance Monitoring**: Built-in execution time measurement
- **File Logging**: Rotating log files with configurable retention
- **Health Checks**: System health monitoring and diagnostics

### Testing & Quality Assurance
- **Comprehensive Test Suite**: Unit, integration, and property-based tests
- **Performance Benchmarks**: Detailed performance analysis and optimization
- **Code Quality**: Clippy linting, formatting, and security audits
- **Mock Testing**: Isolated testing with mock implementations
- **CI/CD Ready**: Automated testing and deployment pipelines

### Developer Experience
- **Makefile**: Comprehensive build system with 30+ targets
- **CLI Tools**: Command-line interface for testing and operations
- **Examples**: Multiple usage examples and trading bot implementations
- **Documentation**: Comprehensive API documentation and guides
- **Configuration**: Flexible configuration management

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
A simple trading bot is available under examples folder.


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

## 🔍 Advanced Logging & Monitoring

### Structured Logging

The library provides enterprise-grade logging with multiple output formats and destinations:

```rust
use deribit_fix_trading::{LoggerConfig, init_advanced_logging};

// Configure advanced logging
let config = LoggerConfig {
    level: tracing::Level::INFO,
    json_format: true,
    file_logging: true,
    console_logging: true,
    jaeger_enabled: true,
    jaeger_endpoint: Some("http://localhost:14268".to_string()),
    log_file_path: Some("logs/trading.log".to_string()),
    service_name: "deribit-trading".to_string(),
    service_version: "0.2.0".to_string(),
};

// Initialize with configuration
let _guard = init_advanced_logging(config)?;
```

### Environment-Based Configuration

```bash
# Set logging configuration via environment variables
export RUST_LOG=info
export LOG_JSON_FORMAT=true
export LOG_FILE_ENABLED=true
export LOG_CONSOLE_ENABLED=true
export JAEGER_ENABLED=true
export JAEGER_ENDPOINT=http://localhost:14268
export LOG_FILE_PATH=logs/trading.log
export SERVICE_NAME=deribit-trading

# Initialize from environment
let _guard = init_logging_from_env()?;
```

### Structured Logging Macros

Use structured logging macros for consistent, searchable logs:

```rust
use deribit_fix_trading::{log_order_placed, log_order_cancelled, log_market_data_update};

// Log order placement
log_order_placed!(
    "12345",
    "BTC-PERPETUAL", 
    OrderSide::Buy,
    1.0,
    Some(50000.0)
);

// Log order cancellation
log_order_cancelled!(
    "12345",
    "BTC-PERPETUAL",
    "User requested"
);

// Log market data updates
log_market_data_update!(
    "BTC-PERPETUAL",
    Some(50000.0),
    Some(50001.0),
    Some(1.5)
);
```

### Performance Monitoring

Built-in performance monitoring for critical operations:

```rust
use deribit_fix_trading::performance;

// Measure execution time
let result = performance::measure_execution_time("place_order", || {
    // Your trading logic here
    place_order()
});

// Measure async execution time
let result = performance::measure_async_execution_time("connect_trading", || async {
    client.connect_trading().await
}).await;

// Log memory usage (Linux only)
performance::log_memory_usage();
```

### Metrics Collection

Prometheus-compatible metrics for monitoring:

```rust
use deribit_fix_trading::metrics;

// Initialize metrics
metrics::init_metrics();

// Record trading metrics
metrics::record_order_placed("BTC-PERPETUAL", "buy");
metrics::record_error("connection_failed");
metrics::record_connection(true);
metrics::record_latency("place_order", 150.0);
```

### Distributed Tracing

OpenTelemetry integration for distributed tracing:

```rust
use tracing::{instrument, span, Level};

#[instrument(skip(self), fields(order_id = %order_id))]
async fn place_order(&mut self, order_id: &str) -> Result<OrderResponse> {
    let span = span!(Level::INFO, "place_order", 
        order_id = %order_id,
        symbol = "BTC-PERPETUAL"
    );
    let _enter = span.enter();
    
    // Trading logic here
    Ok(order_response)
}
```

## 🧪 Testing & Quality Assurance

### Comprehensive Test Suite

The project includes extensive testing at multiple levels:

#### Unit Tests
```bash
# Run unit tests
make test-unit

# Run with detailed output
cargo test --lib -- --nocapture
```

#### Integration Tests
```bash
# Run integration tests
make test-integration

# Run specific integration test
cargo test --test trading_integration_tests
```

#### Property-Based Tests
```bash
# Run property-based tests (using proptest)
cargo test --features proptest
```

#### Performance Benchmarks
```bash
# Run all benchmarks
make bench

# Run specific benchmark
cargo bench --bench fix_message_bench
```

### Test Categories

#### FIX Message Tests (`tests/fix_message_tests.rs`)
- Message serialization/deserialization
- Checksum validation
- Field parsing and validation
- Error handling
- Performance tests
- Property-based tests

#### Trading Integration Tests (`tests/trading_integration_tests.rs`)
- Order placement, modification, cancellation
- Mock-based testing
- Error scenarios
- Configuration validation
- Utility function tests

#### Benchmark Tests (`benches/fix_message_bench.rs`)
- Message serialization performance
- Parsing performance
- Order request creation
- Market data operations
- Utility functions

### Code Quality

#### Linting
```bash
# Run clippy
make clippy

# Run pedantic clippy
make clippy-pedantic
```

#### Formatting
```bash
# Format code
make fmt

# Check formatting
make fmt-check
```

#### Security Audits
```bash
# Audit dependencies
make audit
```

### Continuous Integration

#### Quick CI Pipeline
```bash
make ci
```

#### Full CI Pipeline
```bash
make ci-full
```

### Test Configuration

#### Environment Variables for Testing
```bash
# Set test-specific environment
export RUST_LOG=debug
export DERIBIT_TESTNET=true
export DERIBIT_API_KEY=test_key
export DERIBIT_API_SECRET=test_secret
```

#### Test Data Management
- Mock implementations for isolated testing
- Test fixtures and sample data
- Property-based test data generation
- Performance test baselines

## 🛠️ Development & Build System

### Makefile Commands

The project includes a comprehensive Makefile with 30+ targets for development, testing, and deployment:

#### Development Commands
```bash
# Quick development cycle
make quick          # Format, lint, and test

# Full development cycle  
make full           # Format, lint, test, benchmark, and docs

# Build commands
make build          # Build debug version
make build-release  # Build optimized release version
make check          # Check code without building
```

#### Testing Commands
```bash
# Test suites
make test           # Run all tests
make test-unit      # Run unit tests only
make test-integration # Run integration tests only
make test-watch     # Run tests in watch mode
make bench          # Run performance benchmarks
```

#### Code Quality Commands
```bash
# Code formatting and linting
make fmt            # Format code
make fmt-check      # Check code formatting
make clippy         # Run clippy linter
make clippy-pedantic # Run pedantic clippy
make audit          # Audit dependencies for vulnerabilities
```

#### Documentation Commands
```bash
# Documentation
make doc            # Generate documentation
make doc-open       # Generate and open documentation
```

#### Deployment Commands
```bash
# Deployment
make install        # Install the binary
make package        # Create distribution package
make docker-build   # Build Docker image
```

#### Monitoring Commands
```bash
# Monitoring and logs
make logs           # View log files
make metrics        # View metrics endpoint
make health         # Check system health
```

#### Maintenance Commands
```bash
# Maintenance
make clean          # Clean build artifacts
make clean-all      # Clean all artifacts including logs
make update         # Update dependencies
make upgrade        # Upgrade Rust toolchain
```

### Environment Configuration

#### Logging Configuration
```bash
# Set logging level and format
export LOG_LEVEL=info
export LOG_FORMAT=pretty
export LOG_FILE=logs/trading.log

# Enable advanced features
export LOG_JSON_FORMAT=true
export JAEGER_ENABLED=true
export JAEGER_ENDPOINT=http://localhost:14268
```

#### Development Setup
```bash
# Set up development environment
make dev-setup      # Create .env file and directories
make dev-reset      # Reset development environment
```

### CI/CD Integration

#### Quick CI Pipeline
```bash
make ci             # Format check, clippy, and tests
```

#### Full CI Pipeline
```bash
make ci-full        # Full pipeline with benchmarks and audits
```

#### Release Pipeline
```bash
make release-check  # Pre-release validation
make release        # Full release process
```

### Performance Testing

#### Benchmark Suite
```bash
# Run all benchmarks
make bench

# Run specific benchmarks
cargo bench --bench fix_message_bench

# Performance testing
make perf-test      # Run performance tests
```

### Security & Auditing

#### Security Checks
```bash
make security-check # Run security audits
make audit          # Audit dependencies
```

### Help & Information

#### Get Help
```bash
make help           # Show all available commands
make debug-info     # Show debug information
```

### Building

#### Standard Build
```bash
make build          # Debug build
make build-release  # Optimized release build
```

#### Custom Build
```bash
# Build with specific features
cargo build --features "logging,metrics"

# Build for specific target
cargo build --target x86_64-unknown-linux-gnu
```

## 📦 Dependencies

### Core Dependencies
- **tokio**: Async runtime with full features
- **tokio-rustls**: TLS implementation for secure connections
- **rustls**: Modern TLS library
- **serde**: Serialization framework
- **chrono**: Date and time handling
- **uuid**: Unique identifier generation
- **anyhow**: Error handling
- **thiserror**: Custom error types

### Logging & Monitoring
- **tracing**: Structured logging framework
- **tracing-subscriber**: Logging subscribers with JSON and filtering
- **tracing-appender**: File logging with rotation
- **tracing-opentelemetry**: OpenTelemetry integration
- **opentelemetry**: Distributed tracing
- **opentelemetry-jaeger**: Jaeger tracing backend
- **metrics**: Metrics collection
- **metrics-exporter-prometheus**: Prometheus metrics export

### Testing & Development
- **tokio-test**: Async testing utilities
- **mockall**: Mock implementations
- **proptest**: Property-based testing
- **criterion**: Benchmarking framework
- **tempfile**: Temporary file handling

### CLI & Configuration
- **clap**: Command-line argument parsing
- **config**: Configuration management
- **dotenv**: Environment variable loading

### Security & Cryptography
- **sha2**: SHA-256 hashing
- **base64**: Base64 encoding/decoding
- **hex**: Hexadecimal encoding

## 🚀 Production Deployment

### Docker Deployment

#### Dockerfile
```dockerfile
FROM rust:1.70-slim as builder

WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/deribit-fix-trading /usr/local/bin/
COPY --from=builder /app/config.example.json /etc/deribit-trading/

EXPOSE 9090
CMD ["deribit-fix-trading"]
```

#### Build and Run
```bash
# Build Docker image
make docker-build

# Run with environment variables
docker run -e DERIBIT_API_KEY=your_key \
           -e DERIBIT_API_SECRET=your_secret \
           -e DERIBIT_TESTNET=true \
           -p 9090:9090 \
           deribit-fix-trading:latest
```

### Kubernetes Deployment

#### Deployment YAML
```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: deribit-trading
spec:
  replicas: 3
  selector:
    matchLabels:
      app: deribit-trading
  template:
    metadata:
      labels:
        app: deribit-trading
    spec:
      containers:
      - name: deribit-trading
        image: deribit-fix-trading:latest
        ports:
        - containerPort: 9090
        env:
        - name: DERIBIT_API_KEY
          valueFrom:
            secretKeyRef:
              name: deribit-secrets
              key: api-key
        - name: DERIBIT_API_SECRET
          valueFrom:
            secretKeyRef:
              name: deribit-secrets
              key: api-secret
        - name: DERIBIT_TESTNET
          value: "true"
        - name: LOG_LEVEL
          value: "info"
        - name: LOG_JSON_FORMAT
          value: "true"
        resources:
          requests:
            memory: "128Mi"
            cpu: "100m"
          limits:
            memory: "512Mi"
            cpu: "500m"
        livenessProbe:
          httpGet:
            path: /health
            port: 9090
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /ready
            port: 9090
          initialDelaySeconds: 5
          periodSeconds: 5
```

### Monitoring & Observability

#### Prometheus Metrics
```yaml
# prometheus.yml
scrape_configs:
  - job_name: 'deribit-trading'
    static_configs:
      - targets: ['deribit-trading:9090']
    metrics_path: /metrics
    scrape_interval: 15s
```

#### Grafana Dashboard
```json
{
  "dashboard": {
    "title": "Deribit Trading Metrics",
    "panels": [
      {
        "title": "Orders Per Second",
        "type": "graph",
        "targets": [
          {
            "expr": "rate(deribit_trading_orders_total[5m])"
          }
        ]
      },
      {
        "title": "Error Rate",
        "type": "graph", 
        "targets": [
          {
            "expr": "rate(deribit_trading_errors_total[5m])"
          }
        ]
      },
      {
        "title": "Active Connections",
        "type": "singlestat",
        "targets": [
          {
            "expr": "deribit_trading_active_connections"
          }
        ]
      }
    ]
  }
}
```

### Production Configuration

#### Environment Variables
```bash
# Production environment
export DERIBIT_API_KEY=your_production_key
export DERIBIT_API_SECRET=your_production_secret
export DERIBIT_TESTNET=false
export LOG_LEVEL=info
export LOG_JSON_FORMAT=true
export LOG_FILE_ENABLED=true
export LOG_FILE_PATH=/var/log/deribit-trading/trading.log
export JAEGER_ENABLED=true
export JAEGER_ENDPOINT=http://jaeger:14268
export SERVICE_NAME=deribit-trading-prod
```

#### Systemd Service
```ini
[Unit]
Description=Deribit FIX Trading Client
After=network.target

[Service]
Type=simple
User=deribit-trading
Group=deribit-trading
WorkingDirectory=/opt/deribit-trading
ExecStart=/usr/local/bin/deribit-fix-trading
Restart=always
RestartSec=5
Environment=DERIBIT_API_KEY=your_key
Environment=DERIBIT_API_SECRET=your_secret
Environment=DERIBIT_TESTNET=false
Environment=LOG_LEVEL=info
Environment=LOG_JSON_FORMAT=true

[Install]
WantedBy=multi-user.target
```

### Performance Optimization

#### Release Build Configuration
```toml
# Cargo.toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

#### Runtime Optimization
```bash
# Set optimal thread count
export RAYON_NUM_THREADS=4

# Enable CPU optimizations
export RUSTFLAGS="-C target-cpu=native"
```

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
