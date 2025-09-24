use crate::deribit_client::DeribitFixClient;
use crate::fix_message::*;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, info, warn};

/// Order request structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderRequest {
    pub symbol: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub quantity: f64,
    pub price: Option<f64>,      // None for market orders
    pub stop_price: Option<f64>, // For stop orders
    pub time_in_force: TimeInForce,
    pub client_order_id: String,
    pub text: Option<String>, // Optional order text
}

/// Order response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderResponse {
    pub order_id: String,
    pub client_order_id: String,
    pub symbol: String,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub quantity: f64,
    pub filled_quantity: f64,
    pub remaining_quantity: f64,
    pub price: Option<f64>,
    pub average_price: Option<f64>,
    pub status: OrderStatus,
    pub time_in_force: TimeInForce,
    pub created_at: String,
    pub updated_at: String,
    pub text: Option<String>,
}

/// Order modification request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderModifyRequest {
    pub order_id: String,
    pub client_order_id: String,
    pub new_quantity: Option<f64>,
    pub new_price: Option<f64>,
    pub new_stop_price: Option<f64>,
    pub new_time_in_force: Option<TimeInForce>,
}

/// Order cancellation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderCancelRequest {
    pub order_id: String,
    pub client_order_id: String,
    pub symbol: String,
    pub side: OrderSide,
}

/// Trading operations implementation
impl DeribitFixClient {
    /// Place a new order
    pub async fn place_order(&mut self, order_req: OrderRequest) -> Result<OrderResponse> {
        if !self.is_trading_connected() {
            return Err(anyhow::anyhow!("Trading session not connected"));
        }

        let mut msg = self.create_new_order_single_message(&order_req);

        info!("Placing order: {:?}", order_req);
        self.send_trading_message(msg).await?;

        // Wait for execution report
        let execution_report = self.receive_trading_message().await?;

        if execution_report.get_message_type() == MessageType::ExecutionReport {
            let order_response = self.parse_execution_report(&execution_report)?;
            info!("Order placed successfully: {:?}", order_response);
            Ok(order_response)
        } else {
            Err(anyhow::anyhow!(
                "Unexpected message type: {:?}",
                execution_report.get_message_type()
            ))
        }
    }

    /// Modify an existing order
    pub async fn modify_order(&mut self, modify_req: OrderModifyRequest) -> Result<OrderResponse> {
        if !self.is_trading_connected() {
            return Err(anyhow::anyhow!("Trading session not connected"));
        }

        let mut msg = self.create_order_cancel_replace_message(&modify_req);

        info!("Modifying order: {:?}", modify_req);
        self.send_trading_message(msg).await?;

        // Wait for execution report
        let execution_report = self.receive_trading_message().await?;

        if execution_report.get_message_type() == MessageType::ExecutionReport {
            let order_response = self.parse_execution_report(&execution_report)?;
            info!("Order modified successfully: {:?}", order_response);
            Ok(order_response)
        } else {
            Err(anyhow::anyhow!(
                "Unexpected message type: {:?}",
                execution_report.get_message_type()
            ))
        }
    }

    /// Cancel an existing order
    pub async fn cancel_order(&mut self, cancel_req: OrderCancelRequest) -> Result<OrderResponse> {
        if !self.is_trading_connected() {
            return Err(anyhow::anyhow!("Trading session not connected"));
        }

        let mut msg = self.create_order_cancel_request_message(&cancel_req);

        info!("Canceling order: {:?}", cancel_req);
        self.send_trading_message(msg).await?;

        // Wait for execution report
        let execution_report = self.receive_trading_message().await?;

        if execution_report.get_message_type() == MessageType::ExecutionReport {
            let order_response = self.parse_execution_report(&execution_report)?;
            info!("Order canceled successfully: {:?}", order_response);
            Ok(order_response)
        } else {
            Err(anyhow::anyhow!(
                "Unexpected message type: {:?}",
                execution_report.get_message_type()
            ))
        }
    }

    /// Create New Order Single message
    fn create_new_order_single_message(&self, order_req: &OrderRequest) -> FixMessage {
        let mut msg = FixMessage::new();

        // Standard FIX header
        msg.set_field("8", "FIX.4.4");
        msg.set_message_type(MessageType::NewOrderSingle);
        msg.set_sender_comp_id(&self.config.sender_comp_id);
        msg.set_target_comp_id(&self.config.target_comp_id);
        msg.set_msg_seq_num(self.get_next_sequence_number());
        msg.set_sending_time(&self.get_current_time());

        // Order fields
        msg.set_field("11", &order_req.client_order_id); // ClOrdID
        msg.set_field("55", &order_req.symbol); // Symbol
        msg.set_field("54", order_req.side.to_fix_value()); // Side
        msg.set_field("40", order_req.order_type.to_fix_value()); // OrdType
        msg.set_field("38", &order_req.quantity.to_string()); // OrderQty
        msg.set_field("59", order_req.time_in_force.to_fix_value()); // TimeInForce

        // Price fields
        if let Some(price) = order_req.price {
            msg.set_field("44", &price.to_string()); // Price
        }

        if let Some(stop_price) = order_req.stop_price {
            msg.set_field("99", &stop_price.to_string()); // StopPx
        }

        // Optional text
        if let Some(text) = &order_req.text {
            msg.set_field("58", text); // Text
        }

        // Deribit-specific fields
        msg.set_field("100", "BTC-PERPETUAL"); // ExDestination (Deribit specific)

        msg
    }

    /// Create Order Cancel Replace message
    fn create_order_cancel_replace_message(&self, modify_req: &OrderModifyRequest) -> FixMessage {
        let mut msg = FixMessage::new();

        // Standard FIX header
        msg.set_field("8", "FIX.4.4");
        msg.set_message_type(MessageType::OrderCancelReplace);
        msg.set_sender_comp_id(&self.config.sender_comp_id);
        msg.set_target_comp_id(&self.config.target_comp_id);
        msg.set_msg_seq_num(self.get_next_sequence_number());
        msg.set_sending_time(&self.get_current_time());

        // Order identification
        msg.set_field("11", &modify_req.client_order_id); // ClOrdID
        msg.set_field("41", &modify_req.order_id); // OrigClOrdID

        // Modified fields
        if let Some(quantity) = modify_req.new_quantity {
            msg.set_field("38", &quantity.to_string()); // OrderQty
        }

        if let Some(price) = modify_req.new_price {
            msg.set_field("44", &price.to_string()); // Price
        }

        if let Some(stop_price) = modify_req.new_stop_price {
            msg.set_field("99", &stop_price.to_string()); // StopPx
        }

        if let Some(time_in_force) = &modify_req.new_time_in_force {
            msg.set_field("59", time_in_force.to_fix_value()); // TimeInForce
        }

        msg
    }

    /// Create Order Cancel Request message
    fn create_order_cancel_request_message(&self, cancel_req: &OrderCancelRequest) -> FixMessage {
        let mut msg = FixMessage::new();

        // Standard FIX header
        msg.set_field("8", "FIX.4.4");
        msg.set_message_type(MessageType::OrderCancelRequest);
        msg.set_sender_comp_id(&self.config.sender_comp_id);
        msg.set_target_comp_id(&self.config.target_comp_id);
        msg.set_msg_seq_num(self.get_next_sequence_number());
        msg.set_sending_time(&self.get_current_time());

        // Order identification
        msg.set_field("11", &cancel_req.client_order_id); // ClOrdID
        msg.set_field("41", &cancel_req.order_id); // OrigClOrdID
        msg.set_field("55", &cancel_req.symbol); // Symbol
        msg.set_field("54", cancel_req.side.to_fix_value()); // Side

        msg
    }

    /// Parse execution report into OrderResponse
    fn parse_execution_report(&self, msg: &FixMessage) -> Result<OrderResponse> {
        let order_id = msg
            .get_field("37")
            .ok_or_else(|| anyhow::anyhow!("Missing OrderID"))?
            .clone();

        let client_order_id = msg
            .get_field("11")
            .ok_or_else(|| anyhow::anyhow!("Missing ClOrdID"))?
            .clone();

        let symbol = msg
            .get_field("55")
            .ok_or_else(|| anyhow::anyhow!("Missing Symbol"))?
            .clone();

        let side = msg
            .get_field("54")
            .ok_or_else(|| anyhow::anyhow!("Missing Side"))
            .and_then(|s| OrderSide::from_fix_value(s).map_err(|e| anyhow::anyhow!("{}", e)))?;

        let order_type = msg
            .get_field("40")
            .ok_or_else(|| anyhow::anyhow!("Missing OrdType"))
            .and_then(|s| OrderType::from_fix_value(s).map_err(|e| anyhow::anyhow!("{}", e)))?;

        let quantity = msg
            .get_field("38")
            .ok_or_else(|| anyhow::anyhow!("Missing OrderQty"))
            .and_then(|s| {
                s.parse::<f64>()
                    .map_err(|e| anyhow::anyhow!("Invalid OrderQty: {}", e))
            })?;

        let filled_quantity = msg
            .get_field("32")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);

        let remaining_quantity = quantity - filled_quantity;

        let price = msg.get_field("44").and_then(|s| s.parse::<f64>().ok());

        let average_price = msg.get_field("31").and_then(|s| s.parse::<f64>().ok());

        let status = msg
            .get_field("39")
            .ok_or_else(|| anyhow::anyhow!("Missing OrdStatus"))
            .and_then(|s| OrderStatus::from_fix_value(s).map_err(|e| anyhow::anyhow!("{}", e)))?;

        let time_in_force = msg
            .get_field("59")
            .ok_or_else(|| anyhow::anyhow!("Missing TimeInForce"))
            .and_then(|s| TimeInForce::from_fix_value(s).map_err(|e| anyhow::anyhow!("{}", e)))?;

        let created_at = msg
            .get_field("60")
            .unwrap_or(&self.get_current_time())
            .clone();

        let updated_at = self.get_current_time();

        let text = msg.get_field("58").cloned();

        Ok(OrderResponse {
            order_id,
            client_order_id,
            symbol,
            side,
            order_type,
            quantity,
            filled_quantity,
            remaining_quantity,
            price,
            average_price,
            status,
            time_in_force,
            created_at,
            updated_at,
            text,
        })
    }

    /// Get order status by order ID
    pub async fn get_order_status(&mut self, _order_id: &str) -> Result<OrderResponse> {
        // This would typically require a custom message type or using existing execution reports
        // For now, we'll return an error indicating this needs to be implemented
        Err(anyhow::anyhow!(
            "Order status query not implemented - use execution reports for order tracking"
        ))
    }

    /// Get all open orders
    pub async fn get_open_orders(&mut self) -> Result<Vec<OrderResponse>> {
        // This would typically require a custom message type
        // For now, we'll return an error indicating this needs to be implemented
        Err(anyhow::anyhow!(
            "Open orders query not implemented - track orders via execution reports"
        ))
    }
}

/// Helper functions for creating common order types
impl OrderRequest {
    /// Create a market buy order
    pub fn market_buy(symbol: &str, quantity: f64, client_order_id: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            side: OrderSide::Buy,
            order_type: OrderType::Market,
            quantity,
            price: None,
            stop_price: None,
            time_in_force: TimeInForce::ImmediateOrCancel,
            client_order_id: client_order_id.to_string(),
            text: None,
        }
    }

    /// Create a market sell order
    pub fn market_sell(symbol: &str, quantity: f64, client_order_id: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            side: OrderSide::Sell,
            order_type: OrderType::Market,
            quantity,
            price: None,
            stop_price: None,
            time_in_force: TimeInForce::ImmediateOrCancel,
            client_order_id: client_order_id.to_string(),
            text: None,
        }
    }

    /// Create a limit buy order
    pub fn limit_buy(symbol: &str, quantity: f64, price: f64, client_order_id: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            quantity,
            price: Some(price),
            stop_price: None,
            time_in_force: TimeInForce::GoodTillCancel,
            client_order_id: client_order_id.to_string(),
            text: None,
        }
    }

    /// Create a limit sell order
    pub fn limit_sell(symbol: &str, quantity: f64, price: f64, client_order_id: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            side: OrderSide::Sell,
            order_type: OrderType::Limit,
            quantity,
            price: Some(price),
            stop_price: None,
            time_in_force: TimeInForce::GoodTillCancel,
            client_order_id: client_order_id.to_string(),
            text: None,
        }
    }

    /// Create a stop loss order
    pub fn stop_loss(
        symbol: &str,
        quantity: f64,
        stop_price: f64,
        side: OrderSide,
        client_order_id: &str,
    ) -> Self {
        Self {
            symbol: symbol.to_string(),
            side,
            order_type: OrderType::Stop,
            quantity,
            price: None,
            stop_price: Some(stop_price),
            time_in_force: TimeInForce::GoodTillCancel,
            client_order_id: client_order_id.to_string(),
            text: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_request_creation() {
        let order = OrderRequest::limit_buy("BTC-PERPETUAL", 1.0, 50000.0, "test_order_1");

        assert_eq!(order.symbol, "BTC-PERPETUAL");
        assert_eq!(order.side, OrderSide::Buy);
        assert_eq!(order.order_type, OrderType::Limit);
        assert_eq!(order.quantity, 1.0);
        assert_eq!(order.price, Some(50000.0));
        assert_eq!(order.time_in_force, TimeInForce::GoodTillCancel);
    }

    #[test]
    fn test_market_order_creation() {
        let order = OrderRequest::market_sell("ETH-PERPETUAL", 0.5, "market_sell_1");

        assert_eq!(order.symbol, "ETH-PERPETUAL");
        assert_eq!(order.side, OrderSide::Sell);
        assert_eq!(order.order_type, OrderType::Market);
        assert_eq!(order.quantity, 0.5);
        assert_eq!(order.price, None);
        assert_eq!(order.time_in_force, TimeInForce::ImmediateOrCancel);
    }
}
