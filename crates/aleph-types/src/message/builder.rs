use crate::chain::{Address, Chain, Signature};
use crate::channel::Channel;
use crate::item_hash::ItemHash;
use crate::message::{MessageType, ItemType};
use crate::timestamp::Timestamp;
use serde::{Deserialize, Serialize};

/// A message that has been built but not yet hashed.
///
/// This is the first stage of the message creation pipeline. The message content
/// has been assembled but we haven't calculated the hash yet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuiltMessage<T> {
    pub chain: Chain,
    pub sender: Address,
    pub message_type: MessageType,
    pub channel: Option<Channel>,
    pub time: Timestamp,
    pub content: T,
}

/// A message that has been built and hashed but not yet signed.
///
/// This is the second stage of the message creation pipeline. The content hash
/// has been calculated and we know where it will be stored (inline/storage/ipfs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HashedMessage<T> {
    pub chain: Chain,
    pub sender: Address,
    pub message_type: MessageType,
    pub channel: Option<Channel>,
    pub time: Timestamp,
    pub item_hash: ItemHash,
    pub item_type: ItemType,
    pub item_content: Option<String>,
    pub content: T,
}

/// A message that has been built, hashed, and signed.
///
/// This is the final stage before broadcasting. The message is ready to be
/// sent to the Aleph network.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignedMessage<T> {
    pub chain: Chain,
    pub sender: Address,
    pub signature: Signature,
    pub message_type: MessageType,
    pub channel: Option<Channel>,
    pub time: Timestamp,
    pub item_hash: ItemHash,
    pub item_type: ItemType,
    pub item_content: Option<String>,
    pub content: T,
}
