//! Clawd Chain cluster constants, public endpoints and CLAWD unit handling.
//!
//! Every value in this crate describes the live Clawd Chain cluster as it was
//! observed on 2026-12-04. Nothing here talks to the network: the constants
//! are plain data so that wallets, tools and the Lean client can share them.
//! Re-check them against the cluster (`getGenesisHash`, `getClusterNodes`,
//! `getVersion`) before relying on them for anything that moves funds.

#![forbid(unsafe_code)]

pub mod units;

use {solana_address::Address, solana_hash::Hash, std::str::FromStr};

pub use units::{
    format_clawd, format_clawd_with_symbol, parse_clawd, UnitError, CLAWD_DECIMALS, CLAWD_SYMBOL,
    LAMPORTS_PER_CLAWD,
};

/// Human-readable cluster name.
pub const CLUSTER_NAME: &str = "clawd-chain";

/// Base58 genesis hash of the live cluster.
pub const GENESIS_HASH: &str = "BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP";

/// Shred version advertised in gossip. Peers with a different shred version
/// are ignored by the validator.
pub const SHRED_VERSION: u16 = 1106;

/// `feature_set` value reported by `getVersion` on the live validator.
pub const FEATURE_SET: u32 = 3_383_571_666;

/// Validator software the cluster runs (Agave with Alpenglow consensus).
pub const VALIDATOR_SOFTWARE: &str = "agave 4.3.2 + alpenglow";

/// Public gossip entrypoint (IPv4:port).
pub const GOSSIP_ENTRYPOINT: &str = "95.216.154.157:8000";

/// Identity of the single bootstrap validator.
pub const BOOTSTRAP_VALIDATOR_IDENTITY: Address =
    Address::from_str_const("G8n4ULCi7maxGKK6PR5QJ3MzTbhWwPRf4J4cAZkg2HHR");

/// Vote account of the single bootstrap validator.
pub const BOOTSTRAP_VALIDATOR_VOTE: Address =
    Address::from_str_const("6J5BtS3wGG4jsEwDLoKW9AghcT4fty1PfqNMVcMaQVBA");

/// Faucet payout per wallet per cooldown window, in lamports (6,942 CLAWD),
/// as published by https://faucet.clawdchain.trade (checked 2026-12-04).
pub const FAUCET_PAYOUT_LAMPORTS: u64 = 6_942 * LAMPORTS_PER_CLAWD;

/// Faucet cap per source IP per cooldown window, in lamports (13,884 CLAWD,
/// two wallet payouts).
pub const FAUCET_IP_CAP_LAMPORTS: u64 = 2 * FAUCET_PAYOUT_LAMPORTS;

/// Leading zero bits the faucet's proof-of-work challenge requires.
pub const FAUCET_POW_BITS: u32 = 20;

/// Faucet cooldown per wallet, in seconds (12 hours).
pub const FAUCET_COOLDOWN_SECS: u64 = 12 * 60 * 60;

/// Public HTTPS endpoints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Endpoints {
    /// JSON-RPC (Solana-compatible).
    pub rpc: &'static str,
    /// Block explorer.
    pub explorer: &'static str,
    /// Faucet (`GET /challenge` for a proof-of-work challenge, `POST /airdrop`).
    pub faucet: &'static str,
    /// REST API.
    pub api: &'static str,
    /// Model Context Protocol endpoint.
    pub mcp: &'static str,
}

/// The public endpoints of the live cluster.
pub const ENDPOINTS: Endpoints = Endpoints {
    rpc: "https://rpc.clawdchain.trade",
    explorer: "https://explorer.clawdchain.trade/explorer",
    faucet: "https://faucet.clawdchain.trade",
    api: "https://api.clawdchain.trade",
    mcp: "https://mcp.clawdchain.trade/mcp",
};

impl Endpoints {
    /// Faucet proof-of-work challenge URL (`GET`).
    pub fn faucet_challenge_url(&self) -> String {
        format!("{}/challenge", self.faucet)
    }

    /// Faucet airdrop URL (`POST`).
    pub fn faucet_airdrop_url(&self) -> String {
        format!("{}/airdrop", self.faucet)
    }

    /// Explorer page for an address.
    pub fn explorer_address_url(&self, address: &Address) -> String {
        format!("{}/address/{address}", explorer_root(self.explorer))
    }

    /// Explorer page for a transaction signature (base58).
    pub fn explorer_tx_url(&self, signature: &str) -> String {
        format!("{}/tx/{signature}", explorer_root(self.explorer))
    }
}

fn explorer_root(explorer: &str) -> &str {
    explorer.strip_suffix("/explorer").unwrap_or(explorer)
}

/// The genesis hash as a [`Hash`].
pub fn genesis_hash() -> Hash {
    Hash::from_str(GENESIS_HASH).expect("GENESIS_HASH is valid base58")
}

/// Returns true when `reported` (a base58 string from `getGenesisHash`)
/// matches Clawd Chain's genesis hash.
pub fn is_clawd_chain_genesis(reported: &str) -> bool {
    reported.trim() == GENESIS_HASH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genesis_hash_decodes_to_32_bytes() {
        assert_eq!(genesis_hash().to_string(), GENESIS_HASH);
        assert!(is_clawd_chain_genesis(
            " BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP\n"
        ));
        assert!(!is_clawd_chain_genesis(
            "5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d"
        ));
    }

    #[test]
    fn validator_keys_round_trip() {
        assert_eq!(
            BOOTSTRAP_VALIDATOR_IDENTITY.to_string(),
            "G8n4ULCi7maxGKK6PR5QJ3MzTbhWwPRf4J4cAZkg2HHR"
        );
        assert_eq!(
            BOOTSTRAP_VALIDATOR_VOTE.to_string(),
            "6J5BtS3wGG4jsEwDLoKW9AghcT4fty1PfqNMVcMaQVBA"
        );
    }

    #[test]
    fn endpoint_helpers() {
        assert_eq!(
            ENDPOINTS.faucet_challenge_url(),
            "https://faucet.clawdchain.trade/challenge"
        );
        assert_eq!(
            ENDPOINTS.faucet_airdrop_url(),
            "https://faucet.clawdchain.trade/airdrop"
        );
        assert_eq!(
            ENDPOINTS.explorer_address_url(&BOOTSTRAP_VALIDATOR_VOTE),
            "https://explorer.clawdchain.trade/address/6J5BtS3wGG4jsEwDLoKW9AghcT4fty1PfqNMVcMaQVBA"
        );
        let entry: std::net::SocketAddr = GOSSIP_ENTRYPOINT.parse().unwrap();
        assert_eq!(entry.port(), 8000);
    }

    #[test]
    fn faucet_constants() {
        assert_eq!(format_clawd_with_symbol(FAUCET_PAYOUT_LAMPORTS), "6942 CLAWD");
        assert_eq!(FAUCET_PAYOUT_LAMPORTS, 6_942_000_000_000);
        assert_eq!(format_clawd_with_symbol(FAUCET_IP_CAP_LAMPORTS), "13884 CLAWD");
        assert_eq!(FAUCET_POW_BITS, 20);
        assert_eq!(FAUCET_COOLDOWN_SECS, 43_200);
    }
}
