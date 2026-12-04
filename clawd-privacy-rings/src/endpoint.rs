//! Endpoint configuration. The API key is kept out of `Debug` output and
//! out of every error this crate produces.

use std::fmt;

/// Helius-hosted networks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Mainnet,
    Devnet,
}

/// Where requests go: `{base}/{method}[?api-key=KEY]`.
#[derive(Clone, PartialEq, Eq)]
pub struct Endpoint {
    base: String,
    api_key: Option<String>,
}

impl fmt::Debug for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Endpoint")
            .field("base", &self.base)
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

impl Endpoint {
    /// Local privacy stack default.
    pub const LOCAL_BASE: &'static str = "http://127.0.0.1:8784";

    /// Helius mainnet or devnet with an API key.
    pub fn helius(network: Network, api_key: impl Into<String>) -> Self {
        let base = match network {
            Network::Mainnet => "https://mainnet.helius-rpc.com/v1/spr",
            Network::Devnet => "https://devnet.helius-rpc.com/v1/spr",
        };
        Self {
            base: base.to_string(),
            api_key: Some(api_key.into()),
        }
    }

    /// `http://127.0.0.1:8784`, no key.
    pub fn local() -> Self {
        Self::custom(Self::LOCAL_BASE)
    }

    /// Any base URL (trailing `/` removed), no key. Use this for a
    /// self-hosted or future Clawd Chain privacy indexer.
    pub fn custom(base: impl Into<String>) -> Self {
        let mut base = base.into();
        while base.ends_with('/') {
            base.pop();
        }
        Self {
            base,
            api_key: None,
        }
    }

    /// Adds an `api-key` query parameter to a custom endpoint.
    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Base URL without key.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Full URL for a method. **Contains the API key**; never log it.
    pub fn url_for(&self, method: &str) -> String {
        match &self.api_key {
            Some(k) => format!("{}/{method}?api-key={k}", self.base),
            None => format!("{}/{method}", self.base),
        }
    }

    /// URL for a method with the key replaced by `<redacted>`; safe to log.
    pub fn redacted_url_for(&self, method: &str) -> String {
        match &self.api_key {
            Some(_) => format!("{}/{method}?api-key=<redacted>", self.base),
            None => format!("{}/{method}", self.base),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_and_redaction() {
        let e = Endpoint::helius(Network::Devnet, "SECRET");
        assert_eq!(
            e.url_for("getUserRecords"),
            "https://devnet.helius-rpc.com/v1/spr/getUserRecords?api-key=SECRET"
        );
        assert!(!format!("{e:?}").contains("SECRET"));
        assert!(!e.redacted_url_for("getUserRecords").contains("SECRET"));
        assert_eq!(
            Endpoint::local().url_for("getMerkleProofs"),
            "http://127.0.0.1:8784/getMerkleProofs"
        );
        assert_eq!(
            Endpoint::custom("https://privacy.example/v1/spr/").url_for("getUserRecords"),
            "https://privacy.example/v1/spr/getUserRecords"
        );
    }
}
