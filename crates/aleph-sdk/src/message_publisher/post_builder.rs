use crate::client::{AlephClient, PublishError};
use aleph_account::Account;
use aleph_types::chain::Address;
use aleph_types::channel::Channel;
use aleph_types::item_hash::{AlephItemHash, ItemHash};
use aleph_types::message::{
    BuiltMessage, HashedMessage, ItemType, Message, MessageType, PostContent, PostType,
    SignedMessage,
};
use aleph_types::timestamp::Timestamp;
use serde::Serialize;

/// Represents the item_content structure for POST messages.
///
/// Field order is significant for hash calculation and must match the Aleph network format.
/// The order is: type, address, content, time, ref (for amend posts)
#[derive(Serialize)]
struct PostItemContent {
    #[serde(rename = "type")]
    post_type: String,
    address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<serde_json::Value>,
    time: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "ref")]
    reference: Option<String>,
}

/// Builder for creating and publishing post messages to the Aleph network.
///
/// Use this builder to construct a post message with optional fields like
/// channel, ref (for amend posts), and custom address.
///
/// # Example
///
/// ```no_run
/// use aleph_sdk::{AlephClient, AlephMessagePublisher};
/// use aleph_account::EthereumAccount;
/// use url::Url;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let client = AlephClient::new(Url::parse("https://api2.aleph.im")?);
/// let account = EthereumAccount::from_private_key("0x...")?;
///
/// let message = client
///     .post(&account)
///     .post_type("my-type")
///     .content(serde_json::json!({"body": "Hello Aleph!"}))
///     .channel("TEST")
///     .send()
///     .await?;
///
/// println!("Created post: {}", message.item_hash);
/// # Ok(())
/// # }
/// ```
pub struct PostBuilder<'a, T, A: Account> {
    client: &'a AlephClient,
    account: &'a A,
    post_type: Option<String>,
    content: Option<T>,
    channel: Option<Channel>,
    ref_hash: Option<String>,
    address: Option<Address>,
}

impl<'a, T, A> PostBuilder<'a, T, A>
where
    T: Serialize,
    A: Account,
{
    /// Creates a new PostBuilder instance.
    ///
    /// This is typically called via `AlephClient::post()` rather than directly.
    pub fn new(client: &'a AlephClient, account: &'a A) -> Self {
        Self {
            client,
            account,
            post_type: None,
            content: None,
            channel: None,
            ref_hash: None,
            address: None,
        }
    }

    /// Sets the post type.
    ///
    /// For amend posts, use `ref_hash()` instead, which automatically sets
    /// the post type to "amend".
    ///
    /// # Arguments
    ///
    /// * `post_type` - A unique identifier for the type of post
    pub fn post_type(mut self, post_type: impl Into<String>) -> Self {
        self.post_type = Some(post_type.into());
        self
    }

    /// Sets the content of the post.
    ///
    /// The content must be serializable to JSON. For inline storage (default),
    /// the serialized content must be less than 50KB.
    ///
    /// # Arguments
    ///
    /// * `content` - The post content (must implement `Serialize`)
    pub fn content(mut self, content: T) -> Self {
        self.content = Some(content);
        self
    }

    /// Sets the channel for the post.
    ///
    /// Channels are used to organize messages by application or use case.
    ///
    /// # Arguments
    ///
    /// * `channel` - The channel name
    pub fn channel(mut self, channel: impl Into<String>) -> Self {
        self.channel = Some(Channel::from(channel.into()));
        self
    }

    /// Sets a reference hash, making this an amend post.
    ///
    /// Amend posts are used to update or modify previous posts.
    ///
    /// # Arguments
    ///
    /// * `ref_hash` - The item hash of the post being amended
    pub fn ref_hash(mut self, ref_hash: impl Into<String>) -> Self {
        self.ref_hash = Some(ref_hash.into());
        self
    }

    /// Sets a custom address for the post owner.
    ///
    /// By default, the post is owned by the account's address. This allows
    /// delegation scenarios where the signer differs from the owner.
    ///
    /// # Arguments
    ///
    /// * `address` - The owner address
    pub fn address(mut self, address: Address) -> Self {
        self.address = Some(address);
        self
    }

    /// Builds, signs, and broadcasts the post message to the Aleph network.
    ///
    /// This method performs the complete message creation pipeline:
    /// 1. Validates required fields
    /// 2. Builds the message structure
    /// 3. Calculates the content hash
    /// 4. Signs the message with the account
    /// 5. Broadcasts to the network
    ///
    /// # Returns
    ///
    /// The created `Message` if successful.
    ///
    /// # Errors
    ///
    /// Returns `PublishError` if:
    /// - Required fields are missing (post_type, content)
    /// - Content is too large for inline storage (>50KB)
    /// - Signing fails
    /// - Network request fails
    pub async fn send(self) -> Result<Message, PublishError> {
        // Stage 1: Build the message
        let built_message = self.build()?;

        // Stage 2: Hash the message
        let hashed_message = self.hash_message(built_message)?;

        // Stage 3: Sign the message
        let signed_message = self.sign_message(hashed_message).await?;

        // Stage 4: Broadcast the message
        let message = super::broadcast::broadcast_message(self.client, signed_message).await?;

        Ok(message)
    }

    /// Stage 1: Build the message structure.
    fn build(&self) -> Result<BuiltMessage<PostContent>, PublishError> {
        // Validate required fields
        let content = self.content.as_ref().ok_or_else(|| {
            PublishError::ValidationError("content is required".to_string())
        })?;

        // post_type is required only for regular posts (not amend posts)
        if self.ref_hash.is_none() && self.post_type.is_none() {
            return Err(PublishError::ValidationError(
                "post_type is required".to_string(),
            ));
        }

        // Determine the address (use custom address if provided, otherwise use account address)
        let sender = self.address.clone().unwrap_or_else(|| {
            Address::from(self.account.address().to_string())
        });

        // Get current timestamp
        let time = Timestamp::now();

        // Create PostContent
        let post_content = if let Some(ref_hash) = &self.ref_hash {
            // This is an amend post
            PostContent {
                post_type: PostType::Amend {
                    reference: ref_hash.clone(),
                },
                content: Some(serde_json::to_value(content)?),
            }
        } else {
            // This is a regular post - post_type is validated above
            PostContent {
                post_type: PostType::Other {
                    post_type: self.post_type.clone().unwrap(),
                },
                content: Some(serde_json::to_value(content)?),
            }
        };

        // Convert from aleph_account::Chain to aleph_types::chain::Chain
        let chain = match self.account.chain() {
            aleph_account::Chain::Ethereum => aleph_types::chain::Chain::Ethereum,
            aleph_account::Chain::Solana => aleph_types::chain::Chain::Sol,
            aleph_account::Chain::Polkadot => aleph_types::chain::Chain::Polkadot,
        };

        Ok(BuiltMessage {
            chain,
            sender,
            message_type: MessageType::Post,
            channel: self.channel.clone(),
            time,
            content: post_content,
        })
    }

    /// Stage 2: Calculate the content hash.
    fn hash_message(
        &self,
        built: BuiltMessage<PostContent>,
    ) -> Result<HashedMessage<PostContent>, PublishError> {
        // Build the item_content structure
        let item_content = match &built.content.post_type {
            PostType::Amend { reference } => PostItemContent {
                post_type: "amend".to_string(),
                address: built.sender.to_string(),
                content: built.content.content.clone(),
                time: built.time.as_f64(),
                reference: Some(reference.clone()),
            },
            PostType::Other { post_type } => PostItemContent {
                post_type: post_type.clone(),
                address: built.sender.to_string(),
                content: built.content.content.clone(),
                time: built.time.as_f64(),
                reference: None,
            },
        };

        // Serialize to JSON using serde (handles escaping, formatting automatically)
        let content_json = serde_json::to_string(&item_content)?;
        let content_bytes = content_json.as_bytes();

        // Validate size for inline storage (max 50KB)
        const MAX_INLINE_SIZE: usize = 50_000;
        if content_bytes.len() > MAX_INLINE_SIZE {
            return Err(PublishError::ContentTooLarge(content_bytes.len()));
        }

        // Calculate the hash
        let item_hash = ItemHash::from(AlephItemHash::from_bytes(content_bytes));

        Ok(HashedMessage {
            chain: built.chain,
            sender: built.sender,
            message_type: built.message_type,
            channel: built.channel,
            time: built.time,
            item_hash,
            item_type: ItemType::Inline,
            item_content: Some(content_json),
            content: built.content,
        })
    }

    /// Stage 3: Sign the message with the account.
    async fn sign_message(
        &self,
        hashed: HashedMessage<PostContent>,
    ) -> Result<SignedMessage<PostContent>, PublishError> {
        // Build the verification buffer: chain\nsender\ntype\nitem_hash
        // This matches the TypeScript SDK's getVerificationBuffer() method
        let chain_str = match hashed.chain {
            aleph_types::chain::Chain::Ethereum => "ETH",
            aleph_types::chain::Chain::Sol => "SOL",
            aleph_types::chain::Chain::Polkadot => "DOT",
            _ => "ETH",
        };

        let verification_buffer = format!(
            "{}\n{}\n{}\n{}",
            chain_str,
            hashed.sender,
            "POST",
            hashed.item_hash
        );

        // Sign with the account
        let signature = self.account.sign(verification_buffer.as_bytes()).await?;

        // Convert from aleph_account::Signature to aleph_types::chain::Signature
        let signature = aleph_types::chain::Signature::from(signature.as_str().to_string());

        Ok(SignedMessage {
            chain: hashed.chain,
            sender: hashed.sender,
            signature,
            message_type: hashed.message_type,
            channel: hashed.channel,
            time: hashed.time,
            item_hash: hashed.item_hash,
            item_type: hashed.item_type,
            item_content: hashed.item_content,
            content: hashed.content,
        })
    }
}
