use crate::fix_message::*;
use crate::logging::{metrics, performance};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use tokio_rustls::TlsConnector;
use tracing::{debug, error, info, instrument, span, warn, Level};

/// Deribit FIX client configuration
#[derive(Debug, Clone)]
pub struct DeribitConfig {
    pub api_key: String,
    pub api_secret: String,
    pub trading_host: String,
    pub trading_port: u16,
    pub market_data_host: String,
    pub market_data_port: u16,
    pub sender_comp_id: String,
    pub target_comp_id: String,
    pub testnet: bool,
}

impl Default for DeribitConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            api_secret: String::new(),
            trading_host: "fix-test.deribit.com".to_string(),
            trading_port: 9880,
            market_data_host: "fix-test.deribit.com".to_string(),
            market_data_port: 9881,
            sender_comp_id: "CLIENT".to_string(),
            target_comp_id: "DERIBIT".to_string(),
            testnet: true,
        }
    }
}

impl DeribitConfig {
    pub fn for_mainnet(api_key: String, api_secret: String) -> Self {
        Self {
            api_key,
            api_secret,
            trading_host: "fix.deribit.com".to_string(),
            trading_port: 9880,
            market_data_host: "fix.deribit.com".to_string(),
            market_data_port: 9881,
            sender_comp_id: "CLIENT".to_string(),
            target_comp_id: "DERIBIT".to_string(),
            testnet: false,
        }
    }

    pub fn for_testnet(api_key: String, api_secret: String) -> Self {
        Self {
            api_key,
            api_secret,
            trading_host: "fix-test.deribit.com".to_string(),
            trading_port: 9880,
            market_data_host: "fix-test.deribit.com".to_string(),
            market_data_port: 9881,
            sender_comp_id: "CLIENT".to_string(),
            target_comp_id: "DERIBIT".to_string(),
            testnet: true,
        }
    }
}

/// Deribit FIX client
pub struct DeribitFixClient {
    pub config: DeribitConfig,
    trading_stream: Option<TlsStream<TcpStream>>,
    market_data_stream: Option<TlsStream<TcpStream>>,
    sequence_number: Arc<AtomicU32>,
    heartbeat_interval: u64,
}

impl DeribitFixClient {
    pub fn new(config: DeribitConfig) -> Self {
        Self {
            config,
            trading_stream: None,
            market_data_stream: None,
            sequence_number: Arc::new(AtomicU32::new(1)),
            heartbeat_interval: 30, // 30 seconds
        }
    }

    /// Connect to Deribit trading session
    #[instrument(skip(self), fields(endpoint = %format!("{}:{}", self.config.trading_host, self.config.trading_port)))]
    pub async fn connect_trading(&mut self) -> Result<()> {
        let span = span!(Level::INFO, "connect_trading",
            endpoint = %format!("{}:{}", self.config.trading_host, self.config.trading_port),
            testnet = self.config.testnet
        );
        let _enter = span.enter();

        info!("Connecting to Deribit trading session...");

        let result = performance::measure_async_execution_time("connect_trading", || async {
            let addr = format!("{}:{}", self.config.trading_host, self.config.trading_port);
            let stream = TcpStream::connect(&addr)
                .await
                .context("Failed to connect to trading endpoint")?;

            let config = rustls::ClientConfig::builder()
                .with_safe_defaults()
                .with_root_certificates(rustls::RootCertStore::empty())
                .with_no_client_auth();
            let connector = TlsConnector::from(std::sync::Arc::new(config));

            let server_name = self
                .config
                .trading_host
                .as_str()
                .try_into()
                .context("Invalid server name")?;
            let tls_stream = connector
                .connect(server_name, stream)
                .await
                .context("Failed to establish TLS connection")?;

            self.trading_stream = Some(tls_stream);

            // Perform logon
            self.logon_trading().await?;

            Ok::<(), anyhow::Error>(())
        })
        .await;

        match result {
            Ok(_) => {
                info!("Successfully connected to Deribit trading session");
                metrics::record_connection(true);
                Ok(())
            }
            Err(e) => {
                error!(error = %e, "Failed to connect to trading session");
                metrics::record_error("connection_failed");
                Err(e)
            }
        }
    }

    /// Connect to Deribit market data session
    pub async fn connect_market_data(&mut self) -> Result<()> {
        info!("Connecting to Deribit market data session...");

        let addr = format!(
            "{}:{}",
            self.config.market_data_host, self.config.market_data_port
        );
        let stream = TcpStream::connect(&addr)
            .await
            .context("Failed to connect to market data endpoint")?;

        let config = rustls::ClientConfig::builder()
            .with_safe_defaults()
            .with_root_certificates(rustls::RootCertStore::empty())
            .with_no_client_auth();
        let connector = TlsConnector::from(std::sync::Arc::new(config));

        let server_name = self
            .config
            .market_data_host
            .as_str()
            .try_into()
            .context("Invalid server name")?;
        let tls_stream = connector
            .connect(server_name, stream)
            .await
            .context("Failed to establish TLS connection")?;

        self.market_data_stream = Some(tls_stream);

        // Perform logon
        self.logon_market_data().await?;

        info!("Successfully connected to Deribit market data session");
        Ok(())
    }

    /// Perform logon to trading session
    async fn logon_trading(&mut self) -> Result<()> {
        let mut logon_msg = self.create_logon_message();

        // Deribit-specific authentication fields
        logon_msg.set_field("553", &self.config.api_key); // Username
        logon_msg.set_field("554", &self.generate_password()); // Password

        self.send_trading_message(logon_msg).await?;

        // Wait for logon response
        let response = self.receive_trading_message().await?;

        if response.get_message_type() == MessageType::Logon {
            info!("Trading logon successful");
            Ok(())
        } else {
            Err(anyhow::anyhow!("Logon failed: {:?}", response))
        }
    }

    /// Perform logon to market data session
    async fn logon_market_data(&mut self) -> Result<()> {
        let mut logon_msg = self.create_logon_message();

        // Deribit-specific authentication fields
        logon_msg.set_field("553", &self.config.api_key); // Username
        logon_msg.set_field("554", &self.generate_password()); // Password

        self.send_market_data_message(logon_msg).await?;

        // Wait for logon response
        let response = self.receive_market_data_message().await?;

        if response.get_message_type() == MessageType::Logon {
            info!("Market data logon successful");
            Ok(())
        } else {
            Err(anyhow::anyhow!("Market data logon failed: {:?}", response))
        }
    }

    /// Create a basic logon message
    fn create_logon_message(&self) -> FixMessage {
        let mut msg = FixMessage::new();

        // Standard FIX header
        msg.set_field("8", "FIX.4.4"); // BeginString
        msg.set_message_type(MessageType::Logon);
        msg.set_sender_comp_id(&self.config.sender_comp_id);
        msg.set_target_comp_id(&self.config.target_comp_id);
        msg.set_msg_seq_num(self.get_next_sequence_number());
        msg.set_sending_time(&self.get_current_time());

        // Logon specific fields
        msg.set_field("98", "0"); // EncryptMethod (None)
        msg.set_field("108", "30"); // HeartBtInt (30 seconds)

        msg
    }

    /// Generate password for Deribit authentication
    fn generate_password(&self) -> String {
        let timestamp = Utc::now().timestamp();
        let _nonce = uuid::Uuid::new_v4().to_string();
        let data = format!("{}_DERIBIT_{}", self.config.api_key, timestamp);

        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        hasher.update(self.config.api_secret.as_bytes());
        let hash = hasher.finalize();

        format!(
            "{}:{}:{}",
            self.config.api_key,
            timestamp,
            hex::encode(hash)
        )
    }

    /// Get current time in FIX format
    pub fn get_current_time(&self) -> String {
        Utc::now().format("%Y%m%d-%H:%M:%S").to_string()
    }

    /// Get next sequence number
    pub fn get_next_sequence_number(&self) -> u32 {
        self.sequence_number.fetch_add(1, Ordering::SeqCst)
    }

    /// Send message to trading session
    pub async fn send_trading_message(&mut self, mut msg: FixMessage) -> Result<()> {
        if let Some(stream) = &mut self.trading_stream {
            let wire_format = msg.to_wire_format();
            debug!("Sending trading message: {}", wire_format);

            stream
                .write_all(wire_format.as_bytes())
                .await
                .context("Failed to send trading message")?;
            stream
                .flush()
                .await
                .context("Failed to flush trading message")?;

            Ok(())
        } else {
            Err(anyhow::anyhow!("Trading session not connected"))
        }
    }

    /// Send message to market data session
    pub async fn send_market_data_message(&mut self, mut msg: FixMessage) -> Result<()> {
        if let Some(stream) = &mut self.market_data_stream {
            let wire_format = msg.to_wire_format();
            debug!("Sending market data message: {}", wire_format);

            stream
                .write_all(wire_format.as_bytes())
                .await
                .context("Failed to send market data message")?;
            stream
                .flush()
                .await
                .context("Failed to flush market data message")?;

            Ok(())
        } else {
            Err(anyhow::anyhow!("Market data session not connected"))
        }
    }

    /// Receive message from trading session
    pub async fn receive_trading_message(&mut self) -> Result<FixMessage> {
        if let Some(stream) = &mut self.trading_stream {
            let mut buffer = vec![0u8; 4096];
            let bytes_read = stream
                .read(&mut buffer)
                .await
                .context("Failed to read trading message")?;

            let message_str = String::from_utf8_lossy(&buffer[..bytes_read]);
            debug!("Received trading message: {}", message_str);

            FixMessage::from_wire_format(&message_str).context("Failed to parse trading message")
        } else {
            Err(anyhow::anyhow!("Trading session not connected"))
        }
    }

    /// Receive message from market data session
    pub async fn receive_market_data_message(&mut self) -> Result<FixMessage> {
        if let Some(stream) = &mut self.market_data_stream {
            let mut buffer = vec![0u8; 4096];
            let bytes_read = stream
                .read(&mut buffer)
                .await
                .context("Failed to read market data message")?;

            let message_str = String::from_utf8_lossy(&buffer[..bytes_read]);
            debug!("Received market data message: {}", message_str);

            FixMessage::from_wire_format(&message_str)
                .context("Failed to parse market data message")
        } else {
            Err(anyhow::anyhow!("Market data session not connected"))
        }
    }

    /// Send heartbeat message
    pub async fn send_heartbeat_trading(&mut self) -> Result<()> {
        let mut msg = FixMessage::new();
        msg.set_field("8", "FIX.4.4");
        msg.set_message_type(MessageType::Heartbeat);
        msg.set_sender_comp_id(&self.config.sender_comp_id);
        msg.set_target_comp_id(&self.config.target_comp_id);
        msg.set_msg_seq_num(self.get_next_sequence_number());
        msg.set_sending_time(&self.get_current_time());

        self.send_trading_message(msg).await
    }

    /// Send heartbeat message to market data
    pub async fn send_heartbeat_market_data(&mut self) -> Result<()> {
        let mut msg = FixMessage::new();
        msg.set_field("8", "FIX.4.4");
        msg.set_message_type(MessageType::Heartbeat);
        msg.set_sender_comp_id(&self.config.sender_comp_id);
        msg.set_target_comp_id(&self.config.target_comp_id);
        msg.set_msg_seq_num(self.get_next_sequence_number());
        msg.set_sending_time(&self.get_current_time());

        self.send_market_data_message(msg).await
    }

    /// Disconnect from trading session
    pub async fn disconnect_trading(&mut self) -> Result<()> {
        if let Some(_) = &self.trading_stream {
            let mut logout_msg = FixMessage::new();
            logout_msg.set_field("8", "FIX.4.4");
            logout_msg.set_message_type(MessageType::Logout);
            logout_msg.set_sender_comp_id(&self.config.sender_comp_id);
            logout_msg.set_target_comp_id(&self.config.target_comp_id);
            logout_msg.set_msg_seq_num(self.get_next_sequence_number());
            logout_msg.set_sending_time(&self.get_current_time());

            self.send_trading_message(logout_msg).await?;
            self.trading_stream = None;
            info!("Disconnected from trading session");
        }
        Ok(())
    }

    /// Disconnect from market data session
    pub async fn disconnect_market_data(&mut self) -> Result<()> {
        if let Some(_) = &self.market_data_stream {
            let mut logout_msg = FixMessage::new();
            logout_msg.set_field("8", "FIX.4.4");
            logout_msg.set_message_type(MessageType::Logout);
            logout_msg.set_sender_comp_id(&self.config.sender_comp_id);
            logout_msg.set_target_comp_id(&self.config.target_comp_id);
            logout_msg.set_msg_seq_num(self.get_next_sequence_number());
            logout_msg.set_sending_time(&self.get_current_time());

            self.send_market_data_message(logout_msg).await?;
            self.market_data_stream = None;
            info!("Disconnected from market data session");
        }
        Ok(())
    }

    /// Check if trading session is connected
    pub fn is_trading_connected(&self) -> bool {
        self.trading_stream.is_some()
    }

    /// Check if market data session is connected
    pub fn is_market_data_connected(&self) -> bool {
        self.market_data_stream.is_some()
    }
}

impl Drop for DeribitFixClient {
    fn drop(&mut self) {
        // Note: We can't use async operations in Drop, so we just log
        if self.is_trading_connected() || self.is_market_data_connected() {
            warn!("DeribitFixClient dropped while still connected. Consider calling disconnect methods explicitly.");
        }
    }
}
