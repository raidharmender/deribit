pub mod deribit_client;
pub mod fix_message;
pub mod market_data;
pub mod trading;

// Re-export main types for easier usage
pub use deribit_client::{DeribitConfig, DeribitFixClient};
pub use fix_message::{
    FixMessage, MessageType, OrderSide, OrderType, TimeInForce, OrderStatus, FixError
};
pub use market_data::{
    MarketDataRequest, SubscriptionType, UpdateType, MarketDataSnapshot,
    OrderBookSnapshot, MarketDataEntry, UpdateAction
};
pub use trading::{
    OrderRequest, OrderResponse, OrderModifyRequest, OrderCancelRequest
};

/// Main error type for the Deribit FIX client
#[derive(Debug, thiserror::Error)]
pub enum DeribitError {
    #[error("FIX protocol error: {0}")]
    FixError(#[from] FixError),
    
    #[error("Connection error: {0}")]
    ConnectionError(String),
    
    #[error("Authentication error: {0}")]
    AuthenticationError(String),
    
    #[error("Trading error: {0}")]
    TradingError(String),
    
    #[error("Market data error: {0}")]
    MarketDataError(String),
    
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("Generic error: {0}")]
    Generic(#[from] anyhow::Error),
}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, DeribitError>;

/// Initialize logging for the application
pub fn init_logging() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init()
        .map_err(|e| DeribitError::Generic(anyhow::anyhow!("Failed to initialize logging: {}", e)))?;
    
    Ok(())
}

/// Initialize logging with a specific log level
pub fn init_logging_with_level(level: &str) -> Result<()> {
    std::env::set_var("RUST_LOG", level);
    init_logging()
}

/// Configuration helper functions
impl DeribitConfig {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("DERIBIT_API_KEY")
            .map_err(|_| DeribitError::ConfigurationError("DERIBIT_API_KEY not set".to_string()))?;
        
        let api_secret = std::env::var("DERIBIT_API_SECRET")
            .map_err(|_| DeribitError::ConfigurationError("DERIBIT_API_SECRET not set".to_string()))?;
        
        let testnet = std::env::var("DERIBIT_TESTNET")
            .unwrap_or_else(|_| "true".to_string())
            .parse::<bool>()
            .unwrap_or(true);
        
        let _sender_comp_id = std::env::var("DERIBIT_SENDER_COMP_ID")
            .unwrap_or_else(|_| "CLIENT".to_string());
        
        Ok(if testnet {
            Self::for_testnet(api_key, api_secret)
        } else {
            Self::for_mainnet(api_key, api_secret)
        })
    }
    
    /// Load configuration from a file
    pub fn from_file(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| DeribitError::ConfigurationError(format!("Failed to read config file: {}", e)))?;
        
        let config: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| DeribitError::ConfigurationError(format!("Invalid JSON config: {}", e)))?;
        
        let api_key = config["api_key"].as_str()
            .ok_or_else(|| DeribitError::ConfigurationError("Missing api_key in config".to_string()))?
            .to_string();
        
        let api_secret = config["api_secret"].as_str()
            .ok_or_else(|| DeribitError::ConfigurationError("Missing api_secret in config".to_string()))?
            .to_string();
        
        let testnet = config["testnet"].as_bool().unwrap_or(true);
        
        Ok(if testnet {
            Self::for_testnet(api_key, api_secret)
        } else {
            Self::for_mainnet(api_key, api_secret)
        })
    }
    
    /// Save configuration to a file
    pub fn save_to_file(&self, path: &str) -> Result<()> {
        let config = serde_json::json!({
            "api_key": self.api_key,
            "api_secret": self.api_secret,
            "testnet": self.testnet,
            "trading_host": self.trading_host,
            "trading_port": self.trading_port,
            "market_data_host": self.market_data_host,
            "market_data_port": self.market_data_port,
            "sender_comp_id": self.sender_comp_id,
            "target_comp_id": self.target_comp_id
        });
        
        std::fs::write(path, serde_json::to_string_pretty(&config)?)
            .map_err(|e| DeribitError::ConfigurationError(format!("Failed to write config file: {}", e)))?;
        
        Ok(())
    }
}

/// Utility functions for common operations
pub mod utils {
    use super::*;
    use chrono::{DateTime, Utc};
    
    /// Generate a unique client order ID
    pub fn generate_client_order_id(prefix: &str) -> String {
        let timestamp = Utc::now().timestamp_millis();
        let random = uuid::Uuid::new_v4().to_string()[..8].to_string();
        format!("{}_{}_{}", prefix, timestamp, random)
    }
    
    /// Format price for Deribit (8 decimal places for BTC)
    pub fn format_price(price: f64, symbol: &str) -> f64 {
        match symbol {
            s if s.contains("BTC") => (price * 1_000_000.0).round() / 1_000_000.0,
            s if s.contains("ETH") => (price * 1_000.0).round() / 1_000.0,
            _ => (price * 100.0).round() / 100.0,
        }
    }
    
    /// Format quantity for Deribit
    pub fn format_quantity(quantity: f64, symbol: &str) -> f64 {
        match symbol {
            s if s.contains("BTC") => (quantity * 1_000_000.0).round() / 1_000_000.0,
            s if s.contains("ETH") => (quantity * 1_000.0).round() / 1_000.0,
            _ => (quantity * 100.0).round() / 100.0,
        }
    }
    
    /// Validate symbol format
    pub fn validate_symbol(symbol: &str) -> Result<()> {
        if symbol.is_empty() {
            return Err(DeribitError::ConfigurationError("Symbol cannot be empty".to_string()));
        }
        
        if !symbol.contains("-") {
            return Err(DeribitError::ConfigurationError("Symbol must contain '-' separator".to_string()));
        }
        
        Ok(())
    }
    
    /// Get current timestamp in FIX format
    pub fn get_fix_timestamp() -> String {
        Utc::now().format("%Y%m%d-%H:%M:%S").to_string()
    }
    
    /// Parse FIX timestamp
    pub fn parse_fix_timestamp(timestamp: &str) -> Result<DateTime<Utc>> {
        DateTime::parse_from_str(timestamp, "%Y%m%d-%H:%M:%S")
            .map_err(|e| DeribitError::Generic(anyhow::anyhow!("Invalid timestamp format: {}", e)))
            .map(|dt| dt.with_timezone(&Utc))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_client_order_id_generation() {
        let id1 = utils::generate_client_order_id("test");
        let id2 = utils::generate_client_order_id("test");
        
        assert!(id1.starts_with("test_"));
        assert!(id2.starts_with("test_"));
        assert_ne!(id1, id2);
    }
    
    #[test]
    fn test_price_formatting() {
        assert_eq!(utils::format_price(50000.123456789, "BTC-PERPETUAL"), 50000.123457);
        assert_eq!(utils::format_price(3000.123456789, "ETH-PERPETUAL"), 3000.123);
    }
    
    #[test]
    fn test_quantity_formatting() {
        assert_eq!(utils::format_quantity(1.123456789, "BTC-PERPETUAL"), 1.123457);
        assert_eq!(utils::format_quantity(10.123456789, "ETH-PERPETUAL"), 10.123);
    }
    
    #[test]
    fn test_symbol_validation() {
        assert!(utils::validate_symbol("BTC-PERPETUAL").is_ok());
        assert!(utils::validate_symbol("ETH-PERPETUAL").is_ok());
        assert!(utils::validate_symbol("").is_err());
        assert!(utils::validate_symbol("BTCPERPETUAL").is_err());
    }
}
