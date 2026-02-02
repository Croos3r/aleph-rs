use crate::account::{Account, Address, Chain, Signature};
use crate::error::AccountError;
use async_trait::async_trait;
use ethers::core::k256::ecdsa::SigningKey;
use ethers::core::utils::to_checksum;
use ethers::signers::{LocalWallet, Signer};
use ethers::types::H160;

/// Ethereum account implementation using ethers library.
///
/// Supports signing messages with Ethereum private keys and produces
/// signatures compatible with the Aleph network's Ethereum message format.
#[derive(Clone, Debug)]
pub struct EthereumAccount {
    wallet: LocalWallet,
    address: Address,
}

impl EthereumAccount {
    /// Creates a new Ethereum account from a private key string.
    ///
    /// # Arguments
    ///
    /// * `private_key` - Hex-encoded private key (with or without "0x" prefix)
    ///
    /// # Example
    ///
    /// ```no_run
    /// use aleph_account::EthereumAccount;
    ///
    /// let account = EthereumAccount::from_private_key(
    ///     "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef"
    /// ).unwrap();
    /// ```
    pub fn from_private_key(private_key: &str) -> Result<Self, AccountError> {
        // Remove "0x" prefix if present
        let key_str = private_key.strip_prefix("0x").unwrap_or(private_key);

        // Parse the hex string to bytes
        let key_bytes = hex::decode(key_str)
            .map_err(|e| AccountError::PrivateKeyError(format!("Invalid hex: {}", e)))?;

        if key_bytes.len() != 32 {
            return Err(AccountError::PrivateKeyError(format!(
                "Private key must be 32 bytes, got {}",
                key_bytes.len()
            )));
        }

        // Create signing key from slice
        let signing_key = SigningKey::from_slice(&key_bytes)
            .map_err(|e| AccountError::PrivateKeyError(format!("Invalid key: {}", e)))?;

        // Create wallet
        let wallet = LocalWallet::from(signing_key);

        // Get address (EIP-55 checksummed format for compatibility with TS SDK)
        let eth_address: H160 = wallet.address();
        let address = Address::from(to_checksum(&eth_address, None));

        Ok(Self { wallet, address })
    }

    /// Creates a new random Ethereum account.
    ///
    /// # Example
    ///
    /// ```
    /// use aleph_account::EthereumAccount;
    ///
    /// let account = EthereumAccount::new_random();
    /// ```
    pub fn new_random() -> Self {
        let wallet = LocalWallet::new(&mut rand::thread_rng());
        let eth_address: H160 = wallet.address();
        let address = Address::from(to_checksum(&eth_address, None));

        Self { wallet, address }
    }
}

#[async_trait]
impl Account for EthereumAccount {
    fn address(&self) -> &Address {
        &self.address
    }

    fn chain(&self) -> Chain {
        Chain::Ethereum
    }

    async fn sign(&self, message: &[u8]) -> Result<Signature, AccountError> {
        // Sign the message using Ethereum's message signing format
        let signature = self
            .wallet
            .sign_message(message)
            .await
            .map_err(|e| AccountError::SigningError(format!("Failed to sign: {}", e)))?;

        // Convert signature to hex string with "0x" prefix
        let sig_str = format!("0x{}", hex::encode(signature.to_vec()));

        Ok(Signature::from(sig_str))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_private_key_with_prefix() {
        let private_key = "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef";
        let account = EthereumAccount::from_private_key(private_key);
        assert!(account.is_ok());
    }

    #[test]
    fn test_from_private_key_without_prefix() {
        let private_key = "1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef";
        let account = EthereumAccount::from_private_key(private_key);
        assert!(account.is_ok());
    }

    #[test]
    fn test_from_private_key_invalid_length() {
        let private_key = "0x1234";
        let account = EthereumAccount::from_private_key(private_key);
        assert!(account.is_err());
    }

    #[test]
    fn test_from_private_key_invalid_hex() {
        let private_key = "0xzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz";
        let account = EthereumAccount::from_private_key(private_key);
        assert!(account.is_err());
    }

    #[test]
    fn test_new_random() {
        let account = EthereumAccount::new_random();
        assert_eq!(account.chain(), Chain::Ethereum);
        assert!(!account.address().as_str().is_empty());
    }

    #[tokio::test]
    async fn test_sign_message() {
        let account = EthereumAccount::new_random();
        let message = b"Hello, Aleph!";
        let signature = account.sign(message).await;
        assert!(signature.is_ok());
        assert!(signature.unwrap().as_str().starts_with("0x"));
    }
}
