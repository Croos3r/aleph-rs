//! Example demonstrating how to create and publish a post message to the Aleph network.
//!
//! This example shows:
//! - Creating an Ethereum account from a private key
//! - Building a post with custom content and metadata
//! - Publishing the post to the Aleph network
//!
//! To run this example, you need to set the ALEPH_PRIVATE_KEY environment variable:
//!
//! ```bash
//! export ALEPH_PRIVATE_KEY="0x1234567890abcdef..."
//! cargo run --example create_post
//! ```

use aleph_account::{Account, EthereumAccount};
use aleph_sdk::{AlephClient, AlephMessagePublisher};
use url::Url;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get private key from environment variable
    let private_key = std::env::var("ALEPH_PRIVATE_KEY")
        .expect("ALEPH_PRIVATE_KEY environment variable not set");

    // Create an Ethereum account from the private key
    let account = EthereumAccount::from_private_key(&private_key)?;
    println!("Using account address: {}", account.address());

    // Create the Aleph client
    let client = AlephClient::new(Url::parse("https://api2.aleph.im")?);
    println!("Connected to Aleph network");

    // Example 1: Simple post with minimal fields
    println!("\n=== Creating a simple post ===");
    let simple_post = client
        .post(&account)
        .post_type("example-simple-post")
        .content(serde_json::json!({
            "body": "Hello Aleph!",
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
        .channel("TEST")
        .send()
        .await?;

    println!("✓ Simple post created!");
    println!("  Item hash: {}", simple_post.item_hash);
    println!("  Sender: {}", simple_post.sender);
    println!("  Message type: {:?}", simple_post.message_type);

    // Example 2: Post with all optional fields
    println!("\n=== Creating a post with all fields ===");
    let full_post = client
        .post(&account)
        .post_type("example-full-post")
        .content(serde_json::json!({
            "title": "My Full Post",
            "body": "This is a post with all optional fields set.",
            "tags": ["example", "rust", "aleph"],
            "metadata": {
                "author": "Rust SDK",
                "version": "0.5.0"
            }
        }))
        .channel("EXAMPLES")
        .send()
        .await?;

    println!("✓ Full post created!");
    println!("  Item hash: {}", full_post.item_hash);
    println!("  Channel: {:?}", full_post.channel);

    // Example 3: Amend post (updating a previous post)
    println!("\n=== Creating an amend post ===");
    let amend_post = client
        .post(&account)
        .ref_hash(simple_post.item_hash.to_string())
        .content(serde_json::json!({
            "body": "Updated content!",
            "timestamp": chrono::Utc::now().to_rfc3339()
        }))
        .channel("TEST")
        .send()
        .await?;

    println!("✓ Amend post created!");
    println!("  Item hash: {}", amend_post.item_hash);
    println!("  Amending: {}", simple_post.item_hash);

    println!("\n=== All posts created successfully! ===");
    println!("\nYou can view these posts at:");
    println!("  https://explorer.aleph.im/address/{}/messages", account.address());

    Ok(())
}
