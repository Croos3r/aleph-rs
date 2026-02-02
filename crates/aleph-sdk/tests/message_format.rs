//! Test that verifies the message format matches the expected API format

use aleph_account::EthereumAccount;
use aleph_sdk::{AlephClient, AlephMessagePublisher};
use url::Url;

/// Integration test that verifies message creation works end-to-end.
/// This test requires network access to the Aleph API.
#[tokio::test]
#[ignore = "requires network access to Aleph API"]
async fn test_post_creation_integration() {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im").unwrap());

    // Use a known test private key (the associated account should have some ALEPH)
    let private_key = "0x4c0883a69102937d6231471b5dbb6204fe512961708279f8e8b1f1b1d5b1b1b1";
    let account = EthereumAccount::from_private_key(private_key).unwrap();

    // Build and send a message
    let result = client
        .post(&account)
        .post_type("test-type")
        .content(serde_json::json!({"body": "test"}))
        .channel("TEST")
        .send()
        .await;

    // The message should be created successfully
    assert!(result.is_ok(), "Post creation failed: {:?}", result.err());

    let message = result.unwrap();
    println!("Message created successfully with hash: {}", message.item_hash);
}
