//! # clawd-pq-key-registry-interface (EXPERIMENTAL, UNAUDITED)
//!
//! Wire formats for a post-quantum (PQ) key registry on Clawd Chain, modelled
//! on the registry Anza described on 2026-12-03: an Ed25519 account owner
//! commits to a 32-byte Merkle root over PQ public keys for several schemes,
//! authorized by the current Ed25519 signature, with a refundable deposit,
//! replaceable or removable at any time.
//!
//! **No program implementing this interface is deployed on Clawd Chain.**
//! [`PROGRAM_ID`] is a placeholder. The formats here are a proposal that the
//! Rust SDK, a future native program and the Lean client can share through
//! the byte-exact vectors in `vectors/pq-key-registry-v1.json`.
//!
//! All integers are little-endian. All hashes are SHA-256.
//!
//! * [`scheme`]: scheme identifiers (u16).
//! * [`commitment`]: leaf/node hashing, the Merkle root, the authority-bound
//!   commitment, and inclusion proofs.
//! * [`instruction`]: instruction data and account lists.
//! * [`state`]: the fixed 120-byte registry record account.
//! * [`processor`]: a pure reference model of the state transitions, used to
//!   pin down semantics for a future on-chain implementation.

#![forbid(unsafe_code)]

pub mod commitment;
pub mod error;
pub mod instruction;
pub mod processor;
pub mod scheme;
pub mod state;

pub use {
    commitment::{
        authority_commitment, leaf_hash, merkle_root, node_hash, verify_inclusion, InclusionProof,
        PqPublicKey, ProofStep,
    },
    error::RegistryError,
    scheme::SchemeId,
};

use solana_address::Address;

/// PLACEHOLDER program id. Valid base58, 32 bytes, chosen as a vanity string
/// in the style of native program ids. Not deployed anywhere. A real
/// deployment must replace this (and bump the vectors).
pub const PROGRAM_ID: Address =
    Address::from_str_const("C1awdPQKeyRegistry1111111111111111111111111");

/// Seed prefix for the record PDA: `[RECORD_SEED, authority]`.
pub const RECORD_SEED: &[u8] = b"pq-key-registry";

/// Maximum number of PQ keys one record may commit to.
pub const MAX_KEYS: usize = 8;

/// Derives the record address for an Ed25519 authority.
pub fn find_record_address(authority: &Address) -> (Address, u8) {
    Address::find_program_address(&[RECORD_SEED, authority.as_ref()], &PROGRAM_ID)
}
