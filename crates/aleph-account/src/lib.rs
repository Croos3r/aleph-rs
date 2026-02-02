//! # Aleph Account
//!
//! Account and wallet management for the Aleph SDK.
//!
//! This crate provides a trait-based abstraction for blockchain accounts
//! that can sign messages for the Aleph network. It currently supports
//! Ethereum accounts with plans to add Solana, Substrate, and other chains.
//!
//! ## Example
//!
//! ```no_run
//! use aleph_account::{Account, EthereumAccount};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let account = EthereumAccount::from_private_key(
//!         "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef"
//!     )?;
//!
//!     let message = b"Hello, Aleph!";
//!     let signature = account.sign(message).await?;
//!     println!("Signature: {}", signature.as_str());
//!
//!     Ok(())
//! }
//! ```

pub mod account;
pub mod error;
pub mod ethereum;

pub use account::{Account, Address, Chain, Signature};
pub use error::AccountError;
pub use ethereum::EthereumAccount;
