use crate::client::{AlephClient, PublishError};
use aleph_types::message::{Message, PostContent, SignedMessage};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

/// Request body for broadcasting a message to the Aleph network.
#[derive(Debug, Serialize)]
struct BroadcastRequest {
    sync: bool,
    message: BroadcastMessage,
}

/// Message structure for the broadcast API.
#[derive(Debug, Serialize)]
struct BroadcastMessage {
    chain: String,
    sender: String,
    #[serde(rename = "type")]
    message_type: String,
    item_hash: String,
    item_type: String,
    item_content: Option<String>,
    time: f64,
    channel: Option<String>,
    signature: String,
}

/// Response from the broadcast API.
#[derive(Debug, Deserialize)]
struct BroadcastResponse {
    message: Option<Message>,
    #[allow(dead_code)]
    message_status: Option<String>,
    error: Option<String>,
}

/// Broadcasts a signed message to the Aleph network.
///
/// # Arguments
///
/// * `client` - The Aleph client
/// * `signed` - The signed message to broadcast
///
/// # Returns
///
/// The created `Message` if successful.
///
/// # Errors
///
/// Returns `PublishError` if the broadcast fails.
pub(super) async fn broadcast_message(
    client: &AlephClient,
    signed: SignedMessage<PostContent>,
) -> Result<Message, PublishError> {
    let request = BroadcastRequest {
        sync: true, // Wait for the message to be processed
        message: BroadcastMessage {
            chain: match signed.chain {
                aleph_types::chain::Chain::Ethereum => "ETH",
                aleph_types::chain::Chain::Sol => "SOL",
                aleph_types::chain::Chain::Polkadot => "DOT",
                _ => "ETH", // Default fallback
            }.to_string(),
            sender: signed.sender.to_string(),
            message_type: "POST".to_string(),
            item_hash: signed.item_hash.to_string(),
            item_type: "inline".to_string(),
            item_content: signed.item_content,
            time: extract_timestamp_value(&signed.time),
            channel: signed.channel.as_ref().map(|c| c.to_string()),
            signature: signed.signature.to_string(),
        },
    };

    // Get the CCN URL from the client
    let url = client.get_ccn_url().join("/api/v0/messages")?;

    // Send the request
    let response = client
        .get_http_client()
        .post(url)
        .json(&request)
        .send()
        .await?;

    let status = response.status();

    match status {
        StatusCode::OK | StatusCode::ACCEPTED => {
            let broadcast_response: BroadcastResponse = response.json().await?;

            if let Some(message) = broadcast_response.message {
                Ok(message)
            } else if let Some(error) = broadcast_response.error {
                Err(PublishError::BroadcastError(error))
            } else {
                Err(PublishError::BroadcastError(
                    "No message returned from API".to_string(),
                ))
            }
        }
        StatusCode::UNPROCESSABLE_ENTITY => {
            let error_text = response.text().await?;
            Err(PublishError::ValidationError(format!(
                "Message validation failed: {}",
                error_text
            )))
        }
        _ => {
            let error_text = response.text().await?;
            Err(PublishError::BroadcastError(format!(
                "HTTP {}: {}",
                status, error_text
            )))
        }
    }
}

/// Extracts the raw f64 value from a Timestamp.
///
/// This is a helper to get the timestamp value for serialization.
fn extract_timestamp_value(timestamp: &aleph_types::timestamp::Timestamp) -> f64 {
    // We need to serialize and deserialize to extract the value
    // This is a bit hacky but works with the current Timestamp API
    serde_json::from_value(serde_json::to_value(timestamp).unwrap()).unwrap()
}
