//! Integration tests for Ethereum account functionality.

use aleph_account::{Account, Chain, EthereumAccount};

#[test]
fn test_ethereum_account_from_private_key() {
    let private_key = "0x4c0883a69102937d6231471b5dbb6204fe512961708279f8e8b1f1b1d5b1b1b1";
    let account = EthereumAccount::from_private_key(private_key).unwrap();

    assert_eq!(account.chain(), Chain::Ethereum);

    // The address should be deterministic for a given private key
    let address = account.address();
    assert!(!address.as_str().is_empty());
    assert!(address.as_str().starts_with("0x"));
    assert_eq!(address.as_str().len(), 42); // 0x + 40 hex chars
}

#[test]
fn test_ethereum_account_from_private_key_without_prefix() {
    let private_key = "4c0883a69102937d6231471b5dbb6204fe512961708279f8e8b1f1b1d5b1b1b1";
    let account = EthereumAccount::from_private_key(private_key).unwrap();

    assert_eq!(account.chain(), Chain::Ethereum);
    assert!(!account.address().as_str().is_empty());
}

#[test]
fn test_ethereum_account_invalid_key_length() {
    let private_key = "0x1234"; // Too short
    let result = EthereumAccount::from_private_key(private_key);

    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("32 bytes"));
}

#[test]
fn test_ethereum_account_invalid_hex() {
    let private_key = "0xzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz";
    let result = EthereumAccount::from_private_key(private_key);

    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.to_string().contains("hex"));
}

#[test]
fn test_ethereum_account_new_random() {
    let account1 = EthereumAccount::new_random();
    let account2 = EthereumAccount::new_random();

    // Random accounts should have different addresses
    assert_ne!(account1.address(), account2.address());

    // Both should be Ethereum accounts
    assert_eq!(account1.chain(), Chain::Ethereum);
    assert_eq!(account2.chain(), Chain::Ethereum);
}

#[tokio::test]
async fn test_ethereum_account_sign_message() {
    let private_key = "0x4c0883a69102937d6231471b5dbb6204fe512961708279f8e8b1f1b1d5b1b1b1";
    let account = EthereumAccount::from_private_key(private_key).unwrap();

    let message = b"Hello, Aleph!";
    let signature = account.sign(message).await.unwrap();

    // Ethereum signatures should start with 0x and be 132 characters (0x + 130 hex chars)
    assert!(signature.as_str().starts_with("0x"));
    assert_eq!(signature.as_str().len(), 132);
}

#[tokio::test]
async fn test_ethereum_account_deterministic_signature() {
    let private_key = "0x4c0883a69102937d6231471b5dbb6204fe512961708279f8e8b1f1b1d5b1b1b1";
    let account = EthereumAccount::from_private_key(private_key).unwrap();

    let message = b"Test message";

    // Sign the same message twice
    let signature1 = account.sign(message).await.unwrap();
    let signature2 = account.sign(message).await.unwrap();

    // Signatures should be the same for the same message and key
    assert_eq!(signature1.as_str(), signature2.as_str());
}

#[tokio::test]
async fn test_ethereum_account_different_messages() {
    let account = EthereumAccount::new_random();

    let message1 = b"Message 1";
    let message2 = b"Message 2";

    let signature1 = account.sign(message1).await.unwrap();
    let signature2 = account.sign(message2).await.unwrap();

    // Different messages should produce different signatures
    assert_ne!(signature1.as_str(), signature2.as_str());
}
