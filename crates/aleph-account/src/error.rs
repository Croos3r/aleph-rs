/// Errors that can occur during account operations
#[derive(thiserror::Error, Debug)]
pub enum AccountError {
    /// Failed to sign a message
    #[error("Failed to sign message: {0}")]
    SigningError(String),

    /// Failed to parse private key
    #[error("Failed to parse private key: {0}")]
    PrivateKeyError(String),

    /// Invalid address format
    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    /// Ethereum-specific error
    #[error("Ethereum error: {0}")]
    EthereumError(#[from] ethers::core::types::SignatureError),

    /// Wallet error
    #[error("Wallet error: {0}")]
    WalletError(String),
}
