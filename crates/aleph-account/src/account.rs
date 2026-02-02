use crate::error::AccountError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Supported blockchain types
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub enum Chain {
    #[serde(rename = "ETH")]
    Ethereum,
    #[serde(rename = "SOL")]
    Solana,
    #[serde(rename = "DOT")]
    Polkadot,
}

/// Address on a blockchain
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Address(String);

impl Address {
    pub fn new(address: String) -> Self {
        Self(address)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<String> for Address {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// Cryptographic signature
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Signature(String);

impl Signature {
    pub fn new(signature: String) -> Self {
        Self(signature)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for Signature {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// Core trait for blockchain accounts that can sign messages.
///
/// This trait abstracts the signing logic from the SDK core, enabling
/// support for multiple blockchain types (Ethereum, Solana, Substrate, etc.).
#[async_trait]
pub trait Account: Send + Sync {
    /// Returns the address associated with this account.
    fn address(&self) -> &Address;

    /// Returns the blockchain type for this account.
    fn chain(&self) -> Chain;

    /// Signs a message with this account's private key.
    ///
    /// # Arguments
    ///
    /// * `message` - The message bytes to sign
    ///
    /// # Returns
    ///
    /// A signature string that can be verified using the account's public key.
    async fn sign(&self, message: &[u8]) -> Result<Signature, AccountError>;
}
