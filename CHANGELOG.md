# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Post Creation Feature**: Complete implementation for creating and publishing post messages to the Aleph network
  - New `aleph-account` crate for blockchain account management
    - `Account` trait for abstracting signing logic across different chains
    - `EthereumAccount` implementation with support for private key import and message signing
    - Support for Ethereum, Solana, and Polkadot chain types
  - `AlephMessagePublisher` trait in `aleph-sdk` for publishing messages
  - `PostBuilder` with ergonomic builder pattern API for creating posts
    - Support for inline content storage (<50KB)
    - Optional fields: channel, ref_hash (for amend posts), custom address
    - Automatic message building, hashing, signing, and broadcasting
  - Four-stage message pipeline: build → hash → sign → broadcast
  - Comprehensive error handling with `PublishError` enum
  - Message builder types: `BuiltMessage`, `HashedMessage`, `SignedMessage`
  - `ItemType` enum for content storage selection (inline/storage/ipfs)
  - `Timestamp::now()` method for current timestamp generation
  - Display implementations for `Channel` and `Signature` types

- **CLI Enhancement**: New `create-post` command in `aleph-cli`
  - Create posts directly from the command line
  - Support for all post options: type, content, channel, ref
  - JSON output of created messages

- **Examples**: New `create_post.rs` example demonstrating:
  - Simple post creation
  - Posts with all optional fields
  - Amend posts (updating previous posts)

- **Tests**: Comprehensive test coverage
  - Unit tests for account creation and signing
  - Integration tests for post creation workflow
  - Validation tests for required fields and content size limits

### Changed

- Updated workspace to include `aleph-account` crate
- Enhanced `AlephClient` with internal helper methods for post broadcasting

## [0.5.0] - Previous Release

(Previous changelog entries would go here)
