//! Transport-agnostic request building and response parsing.

use {
    crate::{methods::Method, RpcError, SprError},
    serde_json::{json, Value},
};

/// Builds the single JSON-RPC 2.0 request body for `M` after validating
/// the params.
pub fn request_body<M: Method>(id: &str, params: &M::Params) -> Result<Value, SprError> {
    M::validate(params)?;
    let params =
        serde_json::to_value(params).map_err(|e| SprError::InvalidParams(e.to_string()))?;
    Ok(json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": M::NAME,
        "params": params,
    }))
}

/// Parses a response body. `error` is checked before `result` regardless
/// of the HTTP status.
pub fn parse_response<M: Method>(http_status: u16, body: &[u8]) -> Result<M::Result, SprError> {
    let v: Value = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(e) => {
            return Err(if (200..300).contains(&http_status) {
                SprError::Decode(e.to_string())
            } else {
                SprError::Http {
                    status: http_status,
                }
            })
        }
    };
    if let Some(err) = v.get("error").filter(|e| !e.is_null()) {
        let error: RpcError =
            serde_json::from_value(err.clone()).map_err(|e| SprError::Decode(e.to_string()))?;
        return Err(SprError::Rpc { http_status, error });
    }
    if !(200..300).contains(&http_status) {
        return Err(SprError::Http {
            status: http_status,
        });
    }
    match v.get("result") {
        Some(r) if !r.is_null() => {
            serde_json::from_value(r.clone()).map_err(|e| SprError::Decode(e.to_string()))
        }
        _ => Err(SprError::EmptyResponse),
    }
}
