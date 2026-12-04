//! Errors.

use serde_json::Value;

/// JSON-RPC error object.
#[derive(Debug, Clone, PartialEq, serde_derive::Deserialize)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
    #[serde(default)]
    pub data: Option<Value>,
}

impl RpcError {
    /// Request validation failed, record not found, stale proof root, or
    /// history before the indexed range.
    pub const INVALID_REQUEST: i64 = -32600;
    /// Unknown method or path rejected.
    pub const METHOD_NOT_FOUND: i64 = -32601;
    /// Parameters could not be parsed.
    pub const INVALID_PARAMS: i64 = -32602;
    /// Internal server error.
    pub const INTERNAL: i64 = -32603;
    /// Indexer has not reached `minContextSlot`, the token's slot, or a
    /// `gt`/`gte` filter. Retry later.
    pub const INDEXER_BEHIND: i64 = -32016;

    /// True for -32016.
    pub fn is_indexer_behind(&self) -> bool {
        self.code == Self::INDEXER_BEHIND
    }

    /// `error.data.contextSlot` (the indexer's current slot) for -32016.
    pub fn context_slot(&self) -> Option<u64> {
        self.data.as_ref()?.get("contextSlot")?.as_u64()
    }
}

/// Errors from building requests, transport, and parsing responses.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum SprError {
    #[error("invalid parameters: {0}")]
    InvalidParams(String),
    #[error("JSON-RPC error {code} (HTTP {http_status}): {message}", code = .error.code, message = .error.message)]
    Rpc { http_status: u16, error: RpcError },
    #[error("HTTP {status} without a JSON-RPC error body")]
    Http { status: u16 },
    #[error("could not decode response: {0}")]
    Decode(String),
    #[error("response had neither result nor error")]
    EmptyResponse,
    #[error("transport error: {0}")]
    Transport(String),
}

impl SprError {
    /// True when retrying later may succeed: indexer behind (-32016), HTTP
    /// 429 rate limit, or HTTP 5xx / -32603.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Rpc { http_status, error } => {
                error.is_indexer_behind()
                    || error.code == RpcError::INTERNAL
                    || *http_status == 429
                    || *http_status >= 500
            }
            Self::Http { status } => *status == 429 || *status >= 500,
            Self::Transport(_) => true,
            _ => false,
        }
    }
}
