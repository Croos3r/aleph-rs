use crate::cli::{Cli, CreatePostArgs, GetMessageArgs, MessageCommand};
use aleph_account::{Account, EthereumAccount};
use aleph_sdk::client::{AlephClient, AlephMessageClient};
use aleph_sdk::AlephMessagePublisher;
use clap::Parser;
use url::Url;

mod cli;

async fn handle_message_command(
    aleph_client: &AlephClient,
    command: MessageCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        MessageCommand::Get(GetMessageArgs { item_hash }) => {
            let message = aleph_client.get_message(&item_hash).await?;
            let serialized_message = serde_json::to_string_pretty(&message)?;
            println!("{}", serialized_message);
        }
        MessageCommand::List(message_filter) => {
            let messages = aleph_client.get_messages(&(*message_filter).into()).await?;
            let serialized_messages = serde_json::to_string_pretty(&messages)?;
            println!("{}", serialized_messages);
        }
        MessageCommand::CreatePost(CreatePostArgs {
            private_key,
            post_type,
            content,
            channel,
            ref_hash,
        }) => {
            // Create account from private key
            let account = EthereumAccount::from_private_key(&private_key)?;
            println!("Using account: {}", account.address());

            // Parse the content JSON
            let content_value: serde_json::Value = serde_json::from_str(&content)?;

            // Build the post
            let mut builder = aleph_client.post(&account).post_type(post_type).content(content_value);

            // Add optional fields
            if let Some(channel) = channel {
                builder = builder.channel(channel);
            }

            if let Some(ref_hash) = ref_hash {
                builder = builder.ref_hash(ref_hash);
            }

            // Send the post
            println!("Creating post...");
            let message = builder.send().await?;

            // Print the result
            println!("✓ Post created successfully!");
            println!("  Item hash: {}", message.item_hash);
            println!("  Sender: {}", message.sender);
            println!("  Message type: {:?}", message.message_type);
            if let Some(ref channel) = message.channel {
                println!("  Channel: {}", channel);
            }

            // Also output the full message as JSON
            println!("\nFull message:");
            let serialized_message = serde_json::to_string_pretty(&message)?;
            println!("{}", serialized_message);
        }
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let ccn_url =
        Url::parse("https://api3.aleph.im").unwrap_or_else(|e| panic!("invalid CCN url: {e}"));
    let aleph_client = AlephClient::new(ccn_url);

    match cli.command {
        cli::Commands::Message {
            command: message_command,
        } => handle_message_command(&aleph_client, message_command).await?,
    }

    Ok(())
}
