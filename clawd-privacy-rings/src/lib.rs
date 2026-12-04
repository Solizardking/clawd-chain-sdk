//! # clawd-privacy-rings
//!
//! Typed request/response models and a small client for the **Solana Privacy
//! Rings** indexer JSON-RPC API (Helius, OpenAPI 0.51.2, read 2026-12-04 from
//! <https://www.helius.dev/docs/api-reference/privacy.md>).
//!
//! * One JSON-RPC 2.0 request per HTTP POST to `{base}/{method}`; the body's
//!   `method` must equal the last path segment. Batches are rejected.
//! * Helius bases: `https://mainnet.helius-rpc.com/v1/spr` and
//!   `https://devnet.helius-rpc.com/v1/spr` (`?api-key=` query). Local stack:
//!   `http://127.0.0.1:8784`. [`Endpoint::custom`] accepts any base, for a
//!   future Clawd Chain privacy indexer. Helius only indexes Solana mainnet
//!   and devnet; there is **no Clawd Chain privacy indexer today**.
//! * Always inspect `error` before `result`, even on HTTP 200.
//!
//! The indexer returns ciphertexts. Decryption, nullifier tracking and
//! proof generation are out of scope for this crate (see Helius' `spr-client`
//! / `@heliuslabs/spr` SDKs for full wallet flows).
//!
//! The HTTP client lives behind the `http` feature; without it the crate is
//! transport-agnostic ([`rpc::request_body`] / [`rpc::parse_response`]).

#![forbid(unsafe_code)]

pub mod encoding;
pub mod endpoint;
pub mod error;
pub mod methods;
pub mod rpc;
pub mod types;

#[cfg(feature = "http")]
pub mod client;

pub use {
    encoding::{Base64Bytes, Hash32, Sig64},
    endpoint::{Endpoint, Network},
    error::{RpcError, SprError},
    methods::*,
    types::*,
};

#[cfg(feature = "http")]
pub use client::SprClient;

/// OpenAPI version these models were written against.
pub const API_VERSION: &str = "0.51.2";

/// Maximum transactions per history page (`limit`).
pub const MAX_PAGE_LIMIT: u32 = 1000;
/// Maximum tags / nullifiers / leaves per request.
pub const MAX_ITEMS: usize = 1000;
/// Maximum owners per `getUserRecords` request.
pub const MAX_OWNERS: usize = 100;
