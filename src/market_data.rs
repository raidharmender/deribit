use crate::deribit_client::DeribitFixClient;
use crate::fix_message::*;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, info, warn};

/// Market data subscription request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDataRequest {
    pub symbol: String,
    pub subscription_type: SubscriptionType,
    pub market_depth: Option<u32>, // Number of levels for order book
    pub update_type: UpdateType,
}

/// Subscription type for market data
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SubscriptionType {
    Snapshot,    // One-time snapshot
    Subscribe,   // Continuous updates
    Unsubscribe, // Stop receiving updates
}

impl SubscriptionType {
    pub fn to_fix_value(&self) -> &str {
        match self {
            SubscriptionType::Snapshot => "0",
            SubscriptionType::Subscribe => "1",
            SubscriptionType::Unsubscribe => "2",
        }
    }
}

/// Update type for market data
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UpdateType {
    FullRefresh, // Complete refresh
    Incremental, // Incremental updates
}

impl UpdateType {
    pub fn to_fix_value(&self) -> &str {
        match self {
            UpdateType::FullRefresh => "1",
            UpdateType::Incremental => "2",
        }
    }
}

/// Market data entry (bid/ask)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDataEntry {
    pub price: f64,
    pub quantity: f64,
    pub level: u32,
}

/// Order book snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    pub symbol: String,
    pub bids: Vec<MarketDataEntry>,
    pub asks: Vec<MarketDataEntry>,
    pub timestamp: String,
    pub sequence_number: u32,
}

/// Trade data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeData {
    pub symbol: String,
    pub price: f64,
    pub quantity: f64,
    pub side: OrderSide,
    pub timestamp: String,
    pub trade_id: String,
}

/// Market data snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDataSnapshot {
    pub symbol: String,
    pub bid_price: Option<f64>,
    pub ask_price: Option<f64>,
    pub bid_quantity: Option<f64>,
    pub ask_quantity: Option<f64>,
    pub last_price: Option<f64>,
    pub last_quantity: Option<f64>,
    pub timestamp: String,
}

/// Market data incremental refresh
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketDataIncremental {
    pub symbol: String,
    pub entries: Vec<MarketDataEntry>,
    pub update_action: UpdateAction,
    pub timestamp: String,
}

/// Update action for incremental updates
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UpdateAction {
    New,    // 0
    Change, // 1
    Delete, // 2
}

impl UpdateAction {
    pub fn from_fix_value(value: &str) -> Result<Self, FixError> {
        match value {
            "0" => Ok(UpdateAction::New),
            "1" => Ok(UpdateAction::Change),
            "2" => Ok(UpdateAction::Delete),
            _ => Err(FixError::InvalidFieldValue(format!(
                "Invalid update action: {}",
                value
            ))),
        }
    }

    pub fn to_fix_value(&self) -> &str {
        match self {
            UpdateAction::New => "0",
            UpdateAction::Change => "1",
            UpdateAction::Delete => "2",
        }
    }
}

/// Market data operations implementation
impl DeribitFixClient {
    /// Subscribe to market data
    pub async fn subscribe_market_data(&mut self, request: MarketDataRequest) -> Result<()> {
        if !self.is_market_data_connected() {
            return Err(anyhow::anyhow!("Market data session not connected"));
        }

        let mut msg = self.create_market_data_request_message(&request);

        info!("Subscribing to market data: {:?}", request);
        self.send_market_data_message(msg).await?;

        // Wait for subscription response
        let response = self.receive_market_data_message().await?;

        if response.get_message_type() == MessageType::MarketDataSnapshot {
            info!("Market data subscription successful");
            Ok(())
        } else {
            Err(anyhow::anyhow!(
                "Unexpected response to market data request: {:?}",
                response.get_message_type()
            ))
        }
    }

    /// Unsubscribe from market data
    pub async fn unsubscribe_market_data(&mut self, symbol: &str) -> Result<()> {
        if !self.is_market_data_connected() {
            return Err(anyhow::anyhow!("Market data session not connected"));
        }

        let request = MarketDataRequest {
            symbol: symbol.to_string(),
            subscription_type: SubscriptionType::Unsubscribe,
            market_depth: None,
            update_type: UpdateType::FullRefresh,
        };

        let mut msg = self.create_market_data_request_message(&request);

        info!("Unsubscribing from market data: {}", symbol);
        self.send_market_data_message(msg).await?;

        info!("Market data unsubscription sent");
        Ok(())
    }

    /// Get market data snapshot
    pub async fn get_market_data_snapshot(&mut self, symbol: &str) -> Result<MarketDataSnapshot> {
        if !self.is_market_data_connected() {
            return Err(anyhow::anyhow!("Market data session not connected"));
        }

        let request = MarketDataRequest {
            symbol: symbol.to_string(),
            subscription_type: SubscriptionType::Snapshot,
            market_depth: Some(1), // Top of book
            update_type: UpdateType::FullRefresh,
        };

        let mut msg = self.create_market_data_request_message(&request);

        info!("Requesting market data snapshot for: {}", symbol);
        self.send_market_data_message(msg).await?;

        // Wait for snapshot response
        let response = self.receive_market_data_message().await?;

        if response.get_message_type() == MessageType::MarketDataSnapshot {
            self.parse_market_data_snapshot(&response)
        } else {
            Err(anyhow::anyhow!(
                "Unexpected response to snapshot request: {:?}",
                response.get_message_type()
            ))
        }
    }

    /// Get order book snapshot
    pub async fn get_order_book_snapshot(
        &mut self,
        symbol: &str,
        depth: u32,
    ) -> Result<OrderBookSnapshot> {
        if !self.is_market_data_connected() {
            return Err(anyhow::anyhow!("Market data session not connected"));
        }

        let request = MarketDataRequest {
            symbol: symbol.to_string(),
            subscription_type: SubscriptionType::Snapshot,
            market_depth: Some(depth),
            update_type: UpdateType::FullRefresh,
        };

        let mut msg = self.create_market_data_request_message(&request);

        info!(
            "Requesting order book snapshot for: {} (depth: {})",
            symbol, depth
        );
        self.send_market_data_message(msg).await?;

        // Wait for snapshot response
        let response = self.receive_market_data_message().await?;

        if response.get_message_type() == MessageType::MarketDataSnapshot {
            self.parse_order_book_snapshot(&response)
        } else {
            Err(anyhow::anyhow!(
                "Unexpected response to order book request: {:?}",
                response.get_message_type()
            ))
        }
    }

    /// Create Market Data Request message
    fn create_market_data_request_message(&self, request: &MarketDataRequest) -> FixMessage {
        let mut msg = FixMessage::new();

        // Standard FIX header
        msg.set_field("8", "FIX.4.4");
        msg.set_message_type(MessageType::MarketDataRequest);
        msg.set_sender_comp_id(&self.config.sender_comp_id);
        msg.set_target_comp_id(&self.config.target_comp_id);
        msg.set_msg_seq_num(self.get_next_sequence_number());
        msg.set_sending_time(&self.get_current_time());

        // Market data request fields
        msg.set_field("262", &uuid::Uuid::new_v4().to_string()); // MDReqID
        msg.set_field("263", request.subscription_type.to_fix_value()); // SubscriptionRequestType
        msg.set_field("264", request.update_type.to_fix_value()); // MarketDepth

        // Market depth
        if let Some(depth) = request.market_depth {
            msg.set_field("264", &depth.to_string()); // MarketDepth
        }

        // Symbol
        msg.set_field("55", &request.symbol); // Symbol

        // Deribit-specific fields
        msg.set_field("100", "DERIBIT"); // ExDestination

        msg
    }

    /// Parse market data snapshot message
    fn parse_market_data_snapshot(&self, msg: &FixMessage) -> Result<MarketDataSnapshot> {
        let symbol = msg
            .get_field("55")
            .ok_or_else(|| anyhow::anyhow!("Missing Symbol"))?
            .clone();

        let timestamp = msg
            .get_field("52")
            .unwrap_or(&self.get_current_time())
            .clone();

        // Parse bid/ask data from MDEntryType and MDEntryPx fields
        let mut bid_price = None;
        let mut ask_price = None;
        let mut bid_quantity = None;
        let mut ask_quantity = None;
        let mut last_price = None;
        let mut last_quantity = None;

        // This is a simplified parser - in practice, you'd need to handle
        // repeating groups properly for multiple market data entries
        if let Some(entry_type) = msg.get_field("269") {
            match entry_type.as_str() {
                "0" => {
                    // Bid
                    if let Some(price) = msg.get_field("270").and_then(|s| s.parse::<f64>().ok()) {
                        bid_price = Some(price);
                    }
                    if let Some(qty) = msg.get_field("271").and_then(|s| s.parse::<f64>().ok()) {
                        bid_quantity = Some(qty);
                    }
                }
                "1" => {
                    // Offer/Ask
                    if let Some(price) = msg.get_field("270").and_then(|s| s.parse::<f64>().ok()) {
                        ask_price = Some(price);
                    }
                    if let Some(qty) = msg.get_field("271").and_then(|s| s.parse::<f64>().ok()) {
                        ask_quantity = Some(qty);
                    }
                }
                "2" => {
                    // Trade
                    if let Some(price) = msg.get_field("270").and_then(|s| s.parse::<f64>().ok()) {
                        last_price = Some(price);
                    }
                    if let Some(qty) = msg.get_field("271").and_then(|s| s.parse::<f64>().ok()) {
                        last_quantity = Some(qty);
                    }
                }
                _ => {}
            }
        }

        Ok(MarketDataSnapshot {
            symbol,
            bid_price,
            ask_price,
            bid_quantity,
            ask_quantity,
            last_price,
            last_quantity,
            timestamp,
        })
    }

    /// Parse order book snapshot message
    fn parse_order_book_snapshot(&self, msg: &FixMessage) -> Result<OrderBookSnapshot> {
        let symbol = msg
            .get_field("55")
            .ok_or_else(|| anyhow::anyhow!("Missing Symbol"))?
            .clone();

        let timestamp = msg
            .get_field("52")
            .unwrap_or(&self.get_current_time())
            .clone();

        let sequence_number = msg
            .get_field("34")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);

        // Parse bids and asks from repeating groups
        // This is a simplified implementation - in practice, you'd need to
        // properly handle repeating groups in FIX messages
        let mut bids = Vec::new();
        let mut asks = Vec::new();

        // For now, we'll extract single bid/ask if available
        if let Some(entry_type) = msg.get_field("269") {
            match entry_type.as_str() {
                "0" => {
                    // Bid
                    if let (Some(price), Some(qty)) = (
                        msg.get_field("270").and_then(|s| s.parse::<f64>().ok()),
                        msg.get_field("271").and_then(|s| s.parse::<f64>().ok()),
                    ) {
                        bids.push(MarketDataEntry {
                            price,
                            quantity: qty,
                            level: 1,
                        });
                    }
                }
                "1" => {
                    // Offer/Ask
                    if let (Some(price), Some(qty)) = (
                        msg.get_field("270").and_then(|s| s.parse::<f64>().ok()),
                        msg.get_field("271").and_then(|s| s.parse::<f64>().ok()),
                    ) {
                        asks.push(MarketDataEntry {
                            price,
                            quantity: qty,
                            level: 1,
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(OrderBookSnapshot {
            symbol,
            bids,
            asks,
            timestamp,
            sequence_number,
        })
    }

    /// Parse market data incremental refresh message
    fn parse_market_data_incremental(&self, msg: &FixMessage) -> Result<MarketDataIncremental> {
        let symbol = msg
            .get_field("55")
            .ok_or_else(|| anyhow::anyhow!("Missing Symbol"))?
            .clone();

        let timestamp = msg
            .get_field("52")
            .unwrap_or(&self.get_current_time())
            .clone();

        let update_action = msg
            .get_field("279")
            .ok_or_else(|| anyhow::anyhow!("Missing MDUpdateAction"))
            .and_then(|s| UpdateAction::from_fix_value(s).map_err(|e| anyhow::anyhow!("{}", e)))?;

        let mut entries = Vec::new();

        // Parse market data entry
        if let (Some(price), Some(qty)) = (
            msg.get_field("270").and_then(|s| s.parse::<f64>().ok()),
            msg.get_field("271").and_then(|s| s.parse::<f64>().ok()),
        ) {
            entries.push(MarketDataEntry {
                price,
                quantity: qty,
                level: 1,
            });
        }

        Ok(MarketDataIncremental {
            symbol,
            entries,
            update_action,
            timestamp,
        })
    }

    /// Listen for market data updates (non-blocking)
    pub async fn listen_for_market_data_updates(&mut self) -> Result<Option<MarketDataSnapshot>> {
        if !self.is_market_data_connected() {
            return Err(anyhow::anyhow!("Market data session not connected"));
        }

        // Try to receive a message with a timeout
        // Note: This is a simplified implementation
        // In practice, you'd want to use tokio::time::timeout or similar
        match self.receive_market_data_message().await {
            Ok(msg) => {
                match msg.get_message_type() {
                    MessageType::MarketDataSnapshot => {
                        self.parse_market_data_snapshot(&msg).map(Some)
                    }
                    MessageType::MarketDataIncrementalRefresh => {
                        // Convert incremental to snapshot for simplicity
                        let incremental = self.parse_market_data_incremental(&msg)?;
                        Ok(Some(MarketDataSnapshot {
                            symbol: incremental.symbol,
                            bid_price: incremental.entries.first().map(|e| e.price),
                            ask_price: None,
                            bid_quantity: incremental.entries.first().map(|e| e.quantity),
                            ask_quantity: None,
                            last_price: None,
                            last_quantity: None,
                            timestamp: incremental.timestamp,
                        }))
                    }
                    MessageType::Heartbeat => {
                        debug!("Received heartbeat from market data session");
                        Ok(None)
                    }
                    _ => {
                        warn!(
                            "Unexpected message type in market data: {:?}",
                            msg.get_message_type()
                        );
                        Ok(None)
                    }
                }
            }
            Err(e) => {
                warn!("Error receiving market data message: {}", e);
                Ok(None)
            }
        }
    }
}

/// Helper functions for creating common market data requests
impl MarketDataRequest {
    /// Create a snapshot request
    pub fn snapshot(symbol: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            subscription_type: SubscriptionType::Snapshot,
            market_depth: Some(1),
            update_type: UpdateType::FullRefresh,
        }
    }

    /// Create a subscription request
    pub fn subscribe(symbol: &str, depth: u32) -> Self {
        Self {
            symbol: symbol.to_string(),
            subscription_type: SubscriptionType::Subscribe,
            market_depth: Some(depth),
            update_type: UpdateType::Incremental,
        }
    }

    /// Create an unsubscription request
    pub fn unsubscribe(symbol: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            subscription_type: SubscriptionType::Unsubscribe,
            market_depth: None,
            update_type: UpdateType::FullRefresh,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_market_data_request_creation() {
        let request = MarketDataRequest::snapshot("BTC-PERPETUAL");

        assert_eq!(request.symbol, "BTC-PERPETUAL");
        assert_eq!(request.subscription_type, SubscriptionType::Snapshot);
        assert_eq!(request.market_depth, Some(1));
        assert_eq!(request.update_type, UpdateType::FullRefresh);
    }

    #[test]
    fn test_subscription_request_creation() {
        let request = MarketDataRequest::subscribe("ETH-PERPETUAL", 5);

        assert_eq!(request.symbol, "ETH-PERPETUAL");
        assert_eq!(request.subscription_type, SubscriptionType::Subscribe);
        assert_eq!(request.market_depth, Some(5));
        assert_eq!(request.update_type, UpdateType::Incremental);
    }

    #[test]
    fn test_update_action_parsing() {
        assert_eq!(
            UpdateAction::from_fix_value("0").unwrap(),
            UpdateAction::New
        );
        assert_eq!(
            UpdateAction::from_fix_value("1").unwrap(),
            UpdateAction::Change
        );
        assert_eq!(
            UpdateAction::from_fix_value("2").unwrap(),
            UpdateAction::Delete
        );
        assert!(UpdateAction::from_fix_value("3").is_err());
    }
}
