# aleph-rs

[![CI](https://github.com/aleph-im/aleph-rs/workflows/CI/badge.svg)](https://github.com/aleph-im/aleph-rs/actions)

Rust tools for the Aleph Cloud protocol.
This repository is meant to be a mono-repo for everything related to Aleph Cloud written in Rust.

## Overview

This repository provides four crates:

- **[aleph-types](crates/aleph-types)** - Core type definitions
- **[aleph-sdk](crates/aleph-sdk)** - Rust SDK for interacting with Aleph Cloud nodes
- **[aleph-account](crates/aleph-account)** - Account and wallet management for signing messages
- **[aleph-cli](crates/aleph-cli)** - Command-line interface built on top of the SDK

## Features

- 🦀 **Type-safe** - Strongly typed Rust implementation of the Aleph Cloud protocol
- 🔄 **Async/Await** - Built on Tokio for efficient async operations
- 🧪 **Well-tested** - Comprehensive test suite with CI/CD
- 🌐 **Cross-platform** - Tested on Linux, macOS, and Windows
- 📦 **Modular** - Separate crates for types, SDK, and CLI

## Quick Start

### Using the SDK

Add the following to your `Cargo.toml`:

```toml
[dependencies] 
aleph-sdk = { git = "[https://github.com/aleph-im/aleph-rs](https://github.com/aleph-im/aleph-rs)" } 
aleph-types = { git = "[https://github.com/aleph-im/aleph-rs](https://github.com/aleph-im/aleph-rs)" }
```

#### Reading Messages

```rust
use aleph_sdk::{AlephClient, AlephMessageClient};
use aleph_types::item_hash;
use url::Url;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im")?);

    // Fetch a message from the network
    let item_hash = item_hash!("f3862cf9d3ad73a9e82b1c56fed12627ec51c6d2a1e3189ab3ef289642711b3e");
    let message = client.get_message(&item_hash).await?;

    Ok(())
}
```

#### Creating Posts

```rust
use aleph_sdk::{AlephClient, AlephMessagePublisher};
use aleph_account::EthereumAccount;
use url::Url;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = AlephClient::new(Url::parse("https://api2.aleph.im")?);

    // Create an Ethereum account
    let account = EthereumAccount::from_private_key("0x...")?;

    // Create and publish a post
    let message = client
        .post(&account)
        .post_type("my-app-post")
        .content(serde_json::json!({
            "body": "Hello from Rust SDK!",
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
        .channel("MY-CHANNEL")
        .send()
        .await?;

    println!("Post created: {}", message.item_hash);
    Ok(())
}
```

See the [examples](crates/aleph-sdk/examples/) directory for more usage examples.