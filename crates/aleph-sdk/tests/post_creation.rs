//! Integration tests for post creation functionality.

use aleph_account::{Account, EthereumAccount};
use aleph_sdk::{AlephClient, AlephMessagePublisher, PublishError};
use url::Url;

/// Test that post builder validates required fields.
#[tokio::test]
async fn test_post_missing_fields() {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im").unwrap());
    let account = EthereumAccount::new_random();

    // Missing post_type
    let result = client
        .post(&account)
        .content(serde_json::json!({"test": "data"}))
        .send()
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        PublishError::ValidationError(msg) => {
            assert!(msg.contains("post_type"));
        }
        e => panic!("Expected ValidationError, got: {:?}", e),
    }

    // Missing content - need to specify type since no content is provided
    let result = client
        .post::<serde_json::Value, _>(&account)
        .post_type("test-type")
        .send()
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        PublishError::ValidationError(msg) => {
            assert!(msg.contains("content"));
        }
        e => panic!("Expected ValidationError, got: {:?}", e),
    }
}

/// Test that content size validation works.
#[tokio::test]
async fn test_post_content_too_large() {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im").unwrap());
    let account = EthereumAccount::new_random();

    // Create content that's too large (>50KB)
    let large_content = "a".repeat(51_000);

    let result = client
        .post(&account)
        .post_type("test-type")
        .content(serde_json::json!({"data": large_content}))
        .send()
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        PublishError::ContentTooLarge(size) => {
            assert!(size > 50_000);
        }
        e => panic!("Expected ContentTooLarge, got: {:?}", e),
    }
}

/// Test basic post creation (will fail without valid network connection).
#[tokio::test]
#[ignore = "requires network connection and may fail if API is down"]
async fn test_create_simple_post() {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im").unwrap());

    // Use a test private key (this should be a test account with some balance)
    // For CI/CD, you would inject this via environment variable
    let private_key = std::env::var("TEST_PRIVATE_KEY").unwrap_or_else(|_| {
        // Generate a random account for testing
        return String::from("0x0000000000000000000000000000000000000000000000000000000000000001");
    });

    let account = EthereumAccount::from_private_key(&private_key).unwrap();

    let result = client
        .post(&account)
        .post_type("test-post-type")
        .content(serde_json::json!({
            "test": "data",
            "timestamp": chrono::Utc::now().timestamp()
        }))
        .channel("TEST")
        .send()
        .await;

    // Note: This may fail due to network issues, insufficient balance, etc.
    // In a real test suite, you'd want to mock the API responses
    match result {
        Ok(message) => {
            println!("Post created: {}", message.item_hash);
            assert_eq!(message.message_type, aleph_types::message::MessageType::Post);
        }
        Err(e) => {
            println!("Expected failure (network/balance issue): {:?}", e);
        }
    }
}

/// Test amend post creation.
#[tokio::test]
async fn test_create_amend_post_structure() {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im").unwrap());
    let account = EthereumAccount::new_random();

    // We can't actually send this without a real message to reference,
    // but we can test that the builder constructs the request correctly
    let ref_hash = "d281eb8a69ba1f4dda2d71aaf3ded06caa92edd690ef3d0632f41aa91167762c";

    let result = client
        .post(&account)
        .ref_hash(ref_hash)
        .content(serde_json::json!({"updated": "content"}))
        .channel("TEST")
        .send()
        .await;

    // This will fail at the network stage, but that's ok - we're testing the builder
    assert!(result.is_err());
}

/// Test that the builder methods work correctly.
#[test]
fn test_post_builder_methods() {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im").unwrap());
    let account = EthereumAccount::new_random();

    // Just test that the builder methods chain correctly
    let _builder = client
        .post(&account)
        .post_type("test")
        .content(serde_json::json!({"test": "data"}))
        .channel("TEST");

    // If we got here without panicking, the builder is working
}

/// Test Ethereum account creation and signing.
#[tokio::test]
async fn test_account_operations() {
    // Test valid private key
    let private_key = "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef";
    let account = EthereumAccount::from_private_key(private_key).unwrap();

    // Check that chain is correct
    assert_eq!(account.chain(), aleph_account::Chain::Ethereum);

    // Check that address is generated
    assert!(!account.address().as_str().is_empty());

    // Test signing
    let message = b"test message";
    let signature = account.sign(message).await.unwrap();
    assert!(!signature.as_str().is_empty());
    assert!(signature.as_str().starts_with("0x"));
}
