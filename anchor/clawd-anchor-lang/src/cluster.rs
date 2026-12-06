//! Clawd Chain cluster constants, re-exported from `clawd-chain-cluster`,
//! plus Anchor-typed program ids.

use anchor_lang::prelude::Pubkey;
pub use clawd_chain_cluster::{
    format_clawd, format_clawd_with_symbol, is_clawd_chain_genesis, parse_clawd, Endpoints,
    CLAWD_DECIMALS, CLAWD_SYMBOL, CLUSTER_NAME, ENDPOINTS, FAUCET_COOLDOWN_SECS,
    FAUCET_PAYOUT_LAMPORTS, FEATURE_SET, GENESIS_HASH, LAMPORTS_PER_CLAWD, SHRED_VERSION,
    VALIDATOR_SOFTWARE,
};

/// Public JSON-RPC endpoint (also used as the `clawd` cluster in Anchor.toml).
pub const RPC_URL: &str = ENDPOINTS.rpc;

/// PQ key registry program on Clawd Chain.
pub const PQ_REGISTRY_PROGRAM_ID: Pubkey = crate::pq::PQ_REGISTRY_ID;

/// Lamports -> CLAWD (9 decimals, exact). Alias of the SDK formatter.
pub fn lamports_to_clawd_string(lamports: u64) -> String {
    format_clawd_with_symbol(lamports)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_sdk() {
        assert_eq!(GENESIS_HASH, "BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP");
        assert_eq!(RPC_URL, "https://rpc.clawdchain.trade");
        assert_eq!(
            PQ_REGISTRY_PROGRAM_ID.to_bytes(),
            clawd_pq_key_registry_interface::PROGRAM_ID.to_bytes()
        );
        assert_eq!(LAMPORTS_PER_CLAWD, 1_000_000_000);
    }
}
