use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// FIX 4.4 Message Types
#[derive(Debug, Clone, PartialEq)]
pub enum MessageType {
    Heartbeat,                    // 0
    TestRequest,                  // 1
    ResendRequest,                // 2
    Reject,                       // 3
    SequenceReset,                // 4
    Logout,                       // 5
    Logon,                        // A
    NewOrderSingle,               // D
    OrderCancelRequest,           // F
    OrderCancelReplace,           // G
    ExecutionReport,              // 8
    MarketDataRequest,            // V
    MarketDataSnapshot,           // W
    MarketDataIncrementalRefresh, // X
    Unknown(String),
}

impl MessageType {
    pub fn from_tag(tag: &str) -> Self {
        match tag {
            "0" => MessageType::Heartbeat,
            "1" => MessageType::TestRequest,
            "2" => MessageType::ResendRequest,
            "3" => MessageType::Reject,
            "4" => MessageType::SequenceReset,
            "5" => MessageType::Logout,
            "A" => MessageType::Logon,
            "D" => MessageType::NewOrderSingle,
            "F" => MessageType::OrderCancelRequest,
            "G" => MessageType::OrderCancelReplace,
            "8" => MessageType::ExecutionReport,
            "V" => MessageType::MarketDataRequest,
            "W" => MessageType::MarketDataSnapshot,
            "X" => MessageType::MarketDataIncrementalRefresh,
            _ => MessageType::Unknown(tag.to_string()),
        }
    }

    pub fn to_tag(&self) -> &str {
        match self {
            MessageType::Heartbeat => "0",
            MessageType::TestRequest => "1",
            MessageType::ResendRequest => "2",
            MessageType::Reject => "3",
            MessageType::SequenceReset => "4",
            MessageType::Logout => "5",
            MessageType::Logon => "A",
            MessageType::NewOrderSingle => "D",
            MessageType::OrderCancelRequest => "F",
            MessageType::OrderCancelReplace => "G",
            MessageType::ExecutionReport => "8",
            MessageType::MarketDataRequest => "V",
            MessageType::MarketDataSnapshot => "W",
            MessageType::MarketDataIncrementalRefresh => "X",
            MessageType::Unknown(tag) => tag,
        }
    }
}

/// FIX Message representation
#[derive(Debug, Clone)]
pub struct FixMessage {
    pub fields: HashMap<String, String>,
}

impl FixMessage {
    pub fn new() -> Self {
        Self {
            fields: HashMap::new(),
        }
    }

    pub fn set_field(&mut self, tag: &str, value: &str) {
        self.fields.insert(tag.to_string(), value.to_string());
    }

    pub fn get_field(&self, tag: &str) -> Option<&String> {
        self.fields.get(tag)
    }

    pub fn set_message_type(&mut self, msg_type: MessageType) {
        self.set_field("35", msg_type.to_tag());
    }

    pub fn get_message_type(&self) -> MessageType {
        self.get_field("35")
            .map(|s| MessageType::from_tag(s))
            .unwrap_or(MessageType::Unknown("".to_string()))
    }

    pub fn set_sender_comp_id(&mut self, sender: &str) {
        self.set_field("49", sender);
    }

    pub fn get_sender_comp_id(&self) -> Option<&String> {
        self.get_field("49")
    }

    pub fn set_target_comp_id(&mut self, target: &str) {
        self.set_field("56", target);
    }

    pub fn get_target_comp_id(&self) -> Option<&String> {
        self.get_field("56")
    }

    pub fn set_msg_seq_num(&mut self, seq_num: u32) {
        self.set_field("34", &seq_num.to_string());
    }

    pub fn get_msg_seq_num(&self) -> Option<u32> {
        self.get_field("34").and_then(|s| s.parse().ok())
    }

    pub fn set_sending_time(&mut self, time: &str) {
        self.set_field("52", time);
    }

    pub fn get_sending_time(&self) -> Option<&String> {
        self.get_field("52")
    }

    /// Serialize FIX message to wire format
    pub fn to_wire_format(&self) -> String {
        let mut pairs: Vec<String> = self
            .fields
            .iter()
            .map(|(tag, value)| format!("{}={}", tag, value))
            .collect();

        // Sort by tag number for consistent ordering
        pairs.sort_by_key(|pair| {
            pair.split('=')
                .next()
                .unwrap_or("0")
                .parse::<u32>()
                .unwrap_or(0)
        });

        let body = pairs.join("\x01"); // SOH delimiter
        let checksum = Self::calculate_checksum(&body);

        format!("{}\x01{}={}\x01", body, "10", checksum)
    }

    /// Parse FIX message from wire format
    pub fn from_wire_format(data: &str) -> Result<Self, FixError> {
        let mut fields = HashMap::new();

        // Split by SOH delimiter
        let parts: Vec<&str> = data.split('\x01').collect();

        for part in parts {
            if part.is_empty() {
                continue;
            }

            if let Some((tag, value)) = part.split_once('=') {
                fields.insert(tag.to_string(), value.to_string());
            } else {
                return Err(FixError::InvalidFormat(format!("Invalid field: {}", part)));
            }
        }

        // Verify checksum
        if let Some(checksum_field) = fields.get("10") {
            let body = data
                .split('\x01')
                .filter(|part| !part.is_empty() && !part.starts_with("10="))
                .collect::<Vec<&str>>()
                .join("\x01");

            let calculated_checksum = Self::calculate_checksum(&body);
            if calculated_checksum != *checksum_field {
                return Err(FixError::ChecksumMismatch);
            }
        }

        Ok(Self { fields })
    }

    /// Calculate FIX checksum
    fn calculate_checksum(body: &str) -> String {
        let sum: u32 = body.bytes().map(|b| b as u32).sum();
        format!("{:03}", sum % 256)
    }
}

impl Default for FixMessage {
    fn default() -> Self {
        Self::new()
    }
}

/// FIX Error types
#[derive(Debug, thiserror::Error)]
pub enum FixError {
    #[error("Invalid FIX format: {0}")]
    InvalidFormat(String),

    #[error("Checksum mismatch")]
    ChecksumMismatch,

    #[error("Missing required field: {0}")]
    MissingField(String),

    #[error("Invalid field value: {0}")]
    InvalidFieldValue(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Order side enumeration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OrderSide {
    Buy,  // 1
    Sell, // 2
}

impl OrderSide {
    pub fn to_fix_value(&self) -> &str {
        match self {
            OrderSide::Buy => "1",
            OrderSide::Sell => "2",
        }
    }

    pub fn from_fix_value(value: &str) -> Result<Self, FixError> {
        match value {
            "1" => Ok(OrderSide::Buy),
            "2" => Ok(OrderSide::Sell),
            _ => Err(FixError::InvalidFieldValue(format!(
                "Invalid order side: {}",
                value
            ))),
        }
    }
}

/// Order type enumeration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OrderType {
    Market,    // 1
    Limit,     // 2
    Stop,      // 3
    StopLimit, // 4
}

impl OrderType {
    pub fn to_fix_value(&self) -> &str {
        match self {
            OrderType::Market => "1",
            OrderType::Limit => "2",
            OrderType::Stop => "3",
            OrderType::StopLimit => "4",
        }
    }

    pub fn from_fix_value(value: &str) -> Result<Self, FixError> {
        match value {
            "1" => Ok(OrderType::Market),
            "2" => Ok(OrderType::Limit),
            "3" => Ok(OrderType::Stop),
            "4" => Ok(OrderType::StopLimit),
            _ => Err(FixError::InvalidFieldValue(format!(
                "Invalid order type: {}",
                value
            ))),
        }
    }
}

/// Time in force enumeration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TimeInForce {
    Day,               // 0
    GoodTillCancel,    // 1
    ImmediateOrCancel, // 3
    FillOrKill,        // 4
}

impl TimeInForce {
    pub fn to_fix_value(&self) -> &str {
        match self {
            TimeInForce::Day => "0",
            TimeInForce::GoodTillCancel => "1",
            TimeInForce::ImmediateOrCancel => "3",
            TimeInForce::FillOrKill => "4",
        }
    }

    pub fn from_fix_value(value: &str) -> Result<Self, FixError> {
        match value {
            "0" => Ok(TimeInForce::Day),
            "1" => Ok(TimeInForce::GoodTillCancel),
            "3" => Ok(TimeInForce::ImmediateOrCancel),
            "4" => Ok(TimeInForce::FillOrKill),
            _ => Err(FixError::InvalidFieldValue(format!(
                "Invalid time in force: {}",
                value
            ))),
        }
    }
}

/// Order status enumeration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OrderStatus {
    New,                // 0
    PartiallyFilled,    // 1
    Filled,             // 2
    DoneForDay,         // 3
    Canceled,           // 4
    Replaced,           // 5
    PendingCancel,      // 6
    Stopped,            // 7
    Rejected,           // 8
    Suspended,          // 9
    PendingNew,         // A
    Calculated,         // B
    Expired,            // C
    AcceptedForBidding, // D
    PendingReplace,     // E
}

impl OrderStatus {
    pub fn from_fix_value(value: &str) -> Result<Self, FixError> {
        match value {
            "0" => Ok(OrderStatus::New),
            "1" => Ok(OrderStatus::PartiallyFilled),
            "2" => Ok(OrderStatus::Filled),
            "3" => Ok(OrderStatus::DoneForDay),
            "4" => Ok(OrderStatus::Canceled),
            "5" => Ok(OrderStatus::Replaced),
            "6" => Ok(OrderStatus::PendingCancel),
            "7" => Ok(OrderStatus::Stopped),
            "8" => Ok(OrderStatus::Rejected),
            "9" => Ok(OrderStatus::Suspended),
            "A" => Ok(OrderStatus::PendingNew),
            "B" => Ok(OrderStatus::Calculated),
            "C" => Ok(OrderStatus::Expired),
            "D" => Ok(OrderStatus::AcceptedForBidding),
            "E" => Ok(OrderStatus::PendingReplace),
            _ => Err(FixError::InvalidFieldValue(format!(
                "Invalid order status: {}",
                value
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_serialization() {
        let mut msg = FixMessage::new();
        msg.set_field("8", "FIX.4.4");
        msg.set_field("35", "A");
        msg.set_field("49", "CLIENT");
        msg.set_field("56", "DERIBIT");
        msg.set_field("34", "1");
        msg.set_field("52", "20231201-12:00:00");

        let wire_format = msg.to_wire_format();
        let parsed_msg = FixMessage::from_wire_format(&wire_format).unwrap();

        assert_eq!(msg.get_field("8"), parsed_msg.get_field("8"));
        assert_eq!(msg.get_field("35"), parsed_msg.get_field("35"));
        assert_eq!(msg.get_field("49"), parsed_msg.get_field("49"));
        assert_eq!(msg.get_field("56"), parsed_msg.get_field("56"));
        assert_eq!(msg.get_field("34"), parsed_msg.get_field("34"));
        assert_eq!(msg.get_field("52"), parsed_msg.get_field("52"));
    }

    #[test]
    fn test_message_types() {
        assert_eq!(MessageType::Logon.to_tag(), "A");
        assert_eq!(MessageType::from_tag("A"), MessageType::Logon);
        assert_eq!(MessageType::NewOrderSingle.to_tag(), "D");
        assert_eq!(MessageType::from_tag("D"), MessageType::NewOrderSingle);
    }
}
