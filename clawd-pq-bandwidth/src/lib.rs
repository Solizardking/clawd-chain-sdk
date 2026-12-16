//! # clawd-pq-bandwidth (RESEARCH, UNAUDITED)
//!
//! A small, reproducible model of how post-quantum (PQ) signatures change
//! the number of shreds in a Solana-style block and the shred bandwidth a
//! validator sees, and how much Clawd's Bunker Mode design reduces that
//! growth. The block inputs come from a sample of 480 Solana mainnet
//! blocks (see [`measured`]); everything else is arithmetic over stated
//! parameters. Every constant says where it comes from; anything that is an
//! assumption says so.
//!
//! Run `cargo run -p clawd-pq-bandwidth` to print the tables used in
//! `docs/PQ-BANDWIDTH.md`.
//!
//! This crate is not affiliated with Solana Labs, Anza, the Solana
//! Foundation or Anatoly Yakovenko. It does not claim that Bunker Mode
//! solves bandwidth for Solana.

#![deny(
    clippy::arithmetic_side_effects,
    clippy::default_trait_access,
    clippy::manual_let_else,
    clippy::used_underscore_binding
)]
#![forbid(unsafe_code)]

/// Shred wire layout constants from Agave.
///
/// Source: anza-xyz/agave at commit
/// 72b2a37d06f51196fb9de09d8b67d605702a6d5d (master, 2026-12-16),
/// file `shred/wire-format/src/constants.rs`, which pins these values with
/// `const_assert_eq!`. The per-slot cap is in
/// `cost-model/src/shred_limit.rs` at the same commit.
pub mod agave {
    /// Total wire size of a Merkle data shred (`SIZE_OF_DATA_PAYLOAD`).
    pub const DATA_SHRED_WIRE_BYTES: u64 = 1203;
    /// Total wire size of a Merkle coding shred (`SIZE_OF_CODE_PAYLOAD` =
    /// `PACKET_DATA_SIZE` 1232 minus the 4-byte repair nonce).
    pub const CODE_SHRED_WIRE_BYTES: u64 = 1228;
    /// Ledger-entry bytes one data shred carries (`Data::SIZE_OF_BODY`):
    /// 1203 minus 88 bytes of headers, a 32-byte chained Merkle root and a
    /// 6 x 20-byte Merkle proof.
    pub const DATA_SHRED_BODY_BYTES: u64 = 963;
    /// Body when the shred is resigned by a retransmitter
    /// (`Data::SIZE_OF_BODY_RESIGNED`).
    pub const DATA_SHRED_BODY_BYTES_RESIGNED: u64 = 899;
    /// Data shreds per FEC set (`DATA_SHREDS_PER_FEC_BLOCK`, fixed 32:32).
    pub const DATA_SHREDS_PER_FEC_SET: u64 = 32;
    /// Coding shreds per FEC set (`CODING_SHREDS_PER_FEC_BLOCK`).
    pub const CODE_SHREDS_PER_FEC_SET: u64 = 32;
    /// `DEFAULT_MAX_DATA_SHREDS_PER_SLOT`. Coding shreds have the same cap.
    pub const MAX_DATA_SHREDS_PER_SLOT: u64 = 32_768;
}

/// Target slot time in milliseconds. Solana cut slot times from 400 ms to
/// 200 ms in stages that completed in October 2026
/// (<https://solana.com/upgrades/alpenglow>). The mainnet sample in
/// [`measured`] averaged about 217 ms per slot.
pub const SLOT_MS: u64 = 200;

/// The earlier 400 ms target. The user's third-party figures match it.
pub const LEGACY_SLOT_MS: u64 = 400;

/// Figures supplied by the user from a third-party post. Not verified here.
pub mod user_figures {
    /// "The average block goes from 685 shreds".
    pub const BASELINE_SHREDS: u64 = 685;
    /// "~2,600 with ML-DSA-44".
    pub const ML_DSA_44_SHREDS: u64 = 2_600;
    /// "~4,800 with SLH-DSA-128s".
    pub const SLH_DSA_128S_SHREDS: u64 = 4_800;
    /// "16,384 shred limit".
    pub const SHRED_LIMIT: u64 = 16_384;
    /// "~60 Mbps per validator today".
    pub const TODAY_MBPS: f64 = 60.0;
    /// "~425 Mbps with SLH-DSA".
    pub const SLH_DSA_128S_MBPS: f64 = 425.0;
    /// "~1.45 Gbps if blocks fill the 16,384 shred limit".
    pub const SHRED_LIMIT_MBPS: f64 = 1_450.0;
}

/// Superseded by [`measured`]. 508 is the signature count that reproduces
/// both of the user's figures (685 to ~2,600 for ML-DSA-44 with inline
/// keys, and to ~4,800 for SLH-DSA-128s) under the replacement model. Kept
/// so the user's figures stay reproducible.
pub const FITTED_SIGNATURES_PER_BLOCK: u64 = 508;

/// Measured from Solana mainnet blocks: 480 finalized blocks fetched with
/// read-only `getBlock` calls to the public endpoint
/// `api.mainnet-beta.solana.com`, slots 482,333,888 to 482,351,731
/// (block times 2026-12-16 20:16:36 to 21:21:09 UTC), about one block every
/// 37 slots. Raw per-block numbers:
/// `docs/evidence/pq-bandwidth-mainnet-sample-20261216.csv`.
///
/// Signatures are counted exactly from the serialized transactions. Data
/// shreds are an ESTIMATE: no public RPC returns shreds per block, so this
/// takes the serialized transaction bytes, adds 48 bytes of entry overhead
/// per transaction (as if every entry held one transaction; the upper
/// bound), divides by the 963-byte data shred body and rounds up. It
/// ignores FEC-set padding, so real counts can be higher. The sampled blocks
/// contained no vote transactions (votes left blocks with Alpenglow), so
/// "all" and "non-vote" figures are identical.
pub mod measured {
    /// Blocks in the sample.
    pub const SAMPLE_BLOCKS: u64 = 480;
    /// First sampled slot.
    pub const FIRST_SLOT: u64 = 482_333_888;
    /// Last sampled slot.
    pub const LAST_SLOT: u64 = 482_351_731;
    /// Median estimated data shreds per block.
    pub const MEDIAN_DATA_SHREDS: u64 = 552;
    /// 90th percentile estimated data shreds per block (rounded up).
    pub const P90_DATA_SHREDS: u64 = 1_035;
    /// Largest estimated data shreds per block in the sample.
    pub const MAX_DATA_SHREDS: u64 = 2_018;
    /// Median signatures per block (all transactions; none were votes).
    pub const MEDIAN_SIGNATURES: u64 = 490;
    /// 90th percentile signatures per block (rounded up).
    pub const P90_SIGNATURES: u64 = 728;
    /// Largest signatures per block in the sample.
    pub const MAX_SIGNATURES: u64 = 4_078;
    /// Average milliseconds per slot across the sample (block times have
    /// one-second resolution).
    pub const MS_PER_SLOT: u64 = 217;
}

/// Bytes an Agave ledger entry adds around its transactions: `num_hashes`
/// u64, a 32-byte hash and a u64 transaction count.
pub const ENTRY_OVERHEAD_BYTES: u64 = 48;

/// Estimated data shreds for a block of `tx_count` transactions totalling
/// `tx_bytes` serialized bytes, packed `txs_per_entry` to an entry, without
/// FEC-set padding. This is how [`measured`] was computed (with
/// `txs_per_entry = 1`).
pub fn estimate_data_shreds(tx_bytes: u64, tx_count: u64, txs_per_entry: u64) -> u64 {
    let entries = div_ceil(tx_count, txs_per_entry.max(1));
    let bytes = tx_bytes.saturating_add(entries.saturating_mul(ENTRY_OVERHEAD_BYTES));
    div_ceil(bytes, agave::DATA_SHRED_BODY_BYTES)
}

/// A signature scheme's encoded sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scheme {
    pub name: &'static str,
    pub signature_bytes: u64,
    pub public_key_bytes: u64,
}

/// Ed25519 (RFC 8032): 64-byte signature, 32-byte public key.
pub const ED25519: Scheme = Scheme {
    name: "Ed25519",
    signature_bytes: 64,
    public_key_bytes: 32,
};
/// Falcon-512 (Falcon round-3 specification): 897-byte public key.
/// Signatures are variable length (about 666 bytes on average); 666 is the
/// fixed padded length the `fn-dsa` crate used by `clawd-pq-signatures`
/// emits. FN-DSA (FIPS 206) is not final.
pub const FALCON_512: Scheme = Scheme {
    name: "Falcon-512",
    signature_bytes: 666,
    public_key_bytes: 897,
};
/// ML-DSA-44 (FIPS 204): 2,420-byte signature, 1,312-byte public key.
pub const ML_DSA_44: Scheme = Scheme {
    name: "ML-DSA-44",
    signature_bytes: 2420,
    public_key_bytes: 1312,
};
/// SLH-DSA-128s, SHA2 or SHAKE (FIPS 205): 7,856-byte signature, 32-byte
/// public key.
pub const SLH_DSA_128S: Scheme = Scheme {
    name: "SLH-DSA-128s",
    signature_bytes: 7856,
    public_key_bytes: 32,
};
/// SLH-DSA-128f, SHA2 or SHAKE (FIPS 205): 17,088-byte signature, 32-byte
/// public key.
pub const SLH_DSA_128F: Scheme = Scheme {
    name: "SLH-DSA-128f",
    signature_bytes: 17_088,
    public_key_bytes: 32,
};

/// Schemes in the order the tables print them.
pub const PQ_SCHEMES: [Scheme; 4] = [FALCON_512, ML_DSA_44, SLH_DSA_128S, SLH_DSA_128F];

/// Size of a registry key reference: the 32-byte SHA-256 leaf hash from
/// `clawd-pq-key-registry-interface`.
pub const KEY_REF_BYTES: u64 = 32;
/// Bunker envelope header: version u8, evidence kind u8, scheme id u16.
/// Matches `clawd_pq_signatures::bunker::ENVELOPE_HEADER_LEN`.
pub const BUNKER_HEADER_BYTES: u64 = 4;
/// Out-of-band evidence hash carried in the transaction instead of the
/// PQ signature (SHA-256).
pub const EVIDENCE_HASH_BYTES: u64 = 32;

/// How a PQ signature enters a transaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carriage {
    /// The PQ signature and full PQ public key replace the Ed25519
    /// signature and key. This is the model behind the user's figures.
    ReplaceInlineKey,
    /// As `ReplaceInlineKey`, but the key is a 32-byte registry reference,
    /// so it costs the same as the Ed25519 key it replaces.
    ReplaceKeyRef,
    /// Bunker Mode hybrid: Ed25519 stays, and the transaction adds a
    /// Bunker envelope with the PQ signature and the full PQ key.
    HybridInlineKey,
    /// Bunker Mode hybrid with a 32-byte registry key reference.
    HybridKeyRef,
    /// Bunker Mode hybrid with a key reference and only a 32-byte hash of
    /// the PQ evidence; the signature travels off the shred path. This
    /// changes the trust model (see `docs/PQ-BANDWIDTH.md`).
    HybridOutOfBand,
}

impl Carriage {
    /// Every carriage, in table order.
    pub const ALL: [Self; 5] = [
        Self::ReplaceInlineKey,
        Self::ReplaceKeyRef,
        Self::HybridInlineKey,
        Self::HybridKeyRef,
        Self::HybridOutOfBand,
    ];

    /// Short label.
    pub fn label(self) -> &'static str {
        match self {
            Self::ReplaceInlineKey => "replace, inline key",
            Self::ReplaceKeyRef => "replace, key ref",
            Self::HybridInlineKey => "hybrid, inline key",
            Self::HybridKeyRef => "hybrid, key ref",
            Self::HybridOutOfBand => "hybrid, out-of-band",
        }
    }
}

/// Bytes one PQ-signed signature adds to a block, relative to Ed25519.
pub fn extra_bytes_per_signature(scheme: Scheme, carriage: Carriage) -> u64 {
    let sig_delta = scheme
        .signature_bytes
        .saturating_sub(ED25519.signature_bytes);
    match carriage {
        Carriage::ReplaceInlineKey => sig_delta.saturating_add(
            scheme
                .public_key_bytes
                .saturating_sub(ED25519.public_key_bytes),
        ),
        Carriage::ReplaceKeyRef => {
            sig_delta.saturating_add(KEY_REF_BYTES.saturating_sub(ED25519.public_key_bytes))
        }
        Carriage::HybridInlineKey => BUNKER_HEADER_BYTES
            .saturating_add(scheme.signature_bytes)
            .saturating_add(scheme.public_key_bytes),
        Carriage::HybridKeyRef => BUNKER_HEADER_BYTES
            .saturating_add(scheme.signature_bytes)
            .saturating_add(KEY_REF_BYTES),
        Carriage::HybridOutOfBand => BUNKER_HEADER_BYTES
            .saturating_add(KEY_REF_BYTES)
            .saturating_add(EVIDENCE_HASH_BYTES),
    }
}

/// Block-level inputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockParams {
    /// Data shreds in a block today without PQ signatures.
    pub baseline_data_shreds: u64,
    /// Signatures per block eligible for PQ.
    pub signatures_per_block: u64,
    /// Ledger-entry bytes per data shred (Agave: 963).
    pub data_body_bytes: u64,
    /// Slot time in ms.
    pub slot_ms: u64,
}

impl BlockParams {
    /// Median mainnet block from [`measured`], 200 ms slots.
    pub const fn measured_median() -> Self {
        Self {
            baseline_data_shreds: measured::MEDIAN_DATA_SHREDS,
            signatures_per_block: measured::MEDIAN_SIGNATURES,
            data_body_bytes: agave::DATA_SHRED_BODY_BYTES,
            slot_ms: SLOT_MS,
        }
    }

    /// 90th percentile mainnet block from [`measured`], 200 ms slots.
    pub const fn measured_p90() -> Self {
        Self {
            baseline_data_shreds: measured::P90_DATA_SHREDS,
            signatures_per_block: measured::P90_SIGNATURES,
            data_body_bytes: agave::DATA_SHRED_BODY_BYTES,
            slot_ms: SLOT_MS,
        }
    }

    /// The user's third-party figures: 685 shreds, 508 fitted signatures,
    /// 400 ms slots.
    pub const fn user_figures() -> Self {
        Self {
            baseline_data_shreds: user_figures::BASELINE_SHREDS,
            signatures_per_block: FITTED_SIGNATURES_PER_BLOCK,
            data_body_bytes: agave::DATA_SHRED_BODY_BYTES,
            slot_ms: LEGACY_SLOT_MS,
        }
    }
}

impl Default for BlockParams {
    /// [`Self::measured_median`].
    fn default() -> Self {
        Self::measured_median()
    }
}

/// Ten thousand basis points = 100 %.
pub const FULL_BPS: u64 = 10_000;

/// Estimate for one block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockEstimate {
    /// Bytes added to the block's entries by PQ signatures.
    pub extra_bytes: u64,
    pub data_shreds: u64,
    /// Equal to `data_shreds` under fixed 32:32 FEC sets.
    pub coding_shreds: u64,
    /// Data plus coding shred bytes a validator receives once per slot,
    /// in Mbps.
    pub ingress_mbps: f64,
    /// Ingress plus an equal amount retransmitted: the network-wide
    /// average for Turbine, where every shred a node receives was sent by
    /// some other node. Individual nodes differ widely.
    pub ingress_plus_retransmit_mbps: f64,
    /// True if data shreds exceed Agave's per-slot data shred cap.
    pub exceeds_agave_cap: bool,
}

/// Ceiling division with a zero-divisor guard.
fn div_ceil(n: u64, d: u64) -> u64 {
    match (n.checked_div(d), n.checked_rem(d)) {
        (Some(q), Some(0)) => q,
        (Some(q), Some(_)) => q.saturating_add(1),
        _ => 0,
    }
}

/// Shred bandwidth in Mbps for `data_shreds` data shreds per slot, plus as
/// many coding shreds.
pub fn ingress_mbps(data_shreds: u64, slot_ms: u64) -> f64 {
    if slot_ms == 0 {
        return 0.0;
    }
    let per_pair = agave::DATA_SHRED_WIRE_BYTES.saturating_add(agave::CODE_SHRED_WIRE_BYTES);
    let bits = data_shreds.saturating_mul(per_pair).saturating_mul(8) as f64;
    bits / (slot_ms as f64 / 1000.0) / 1_000_000.0
}

/// Builds a [`BlockEstimate`] for a block whose data shred count is known.
pub fn estimate_for_shreds(data_shreds: u64, extra_bytes: u64, slot_ms: u64) -> BlockEstimate {
    let ingress = ingress_mbps(data_shreds, slot_ms);
    BlockEstimate {
        extra_bytes,
        data_shreds,
        coding_shreds: data_shreds,
        ingress_mbps: ingress,
        ingress_plus_retransmit_mbps: ingress * 2.0,
        exceeds_agave_cap: data_shreds > agave::MAX_DATA_SHREDS_PER_SLOT,
    }
}

/// Estimates a block where `bunker_bps` basis points of the block's
/// eligible signatures are PQ-signed with `scheme` under `carriage`.
/// [`FULL_BPS`] means every eligible signature.
pub fn estimate(
    params: &BlockParams,
    scheme: Scheme,
    carriage: Carriage,
    bunker_bps: u64,
) -> BlockEstimate {
    let bps = bunker_bps.min(FULL_BPS);
    let per_sig = u128::from(extra_bytes_per_signature(scheme, carriage));
    let total = u128::from(params.signatures_per_block)
        .saturating_mul(per_sig)
        .saturating_mul(u128::from(bps))
        .checked_div(u128::from(FULL_BPS))
        .unwrap_or(0);
    let extra = u64::try_from(total).unwrap_or(u64::MAX);
    let extra_shreds = div_ceil(extra, params.data_body_bytes);
    let data_shreds = params.baseline_data_shreds.saturating_add(extra_shreds);
    estimate_for_shreds(data_shreds, extra, params.slot_ms)
}

/// Today's block with no PQ signatures.
pub fn baseline(params: &BlockParams) -> BlockEstimate {
    estimate_for_shreds(params.baseline_data_shreds, 0, params.slot_ms)
}

/// Bytes saved per block at `bunker_bps` by using `better` instead of
/// `worse` for the same scheme.
pub fn bytes_saved(
    params: &BlockParams,
    scheme: Scheme,
    worse: Carriage,
    better: Carriage,
    bunker_bps: u64,
) -> u64 {
    estimate(params, scheme, worse, bunker_bps)
        .extra_bytes
        .saturating_sub(estimate(params, scheme, better, bunker_bps).extra_bytes)
}

/// Signature count implied by a target data shred count under a carriage
/// (the inverse of [`estimate`] at 100 %, before rounding). Shows how
/// [`FITTED_SIGNATURES_PER_BLOCK`] was chosen.
pub fn implied_signatures(
    params: &BlockParams,
    scheme: Scheme,
    carriage: Carriage,
    target_data_shreds: u64,
) -> f64 {
    let extra_shreds = target_data_shreds.saturating_sub(params.baseline_data_shreds);
    let extra_bytes = extra_shreds.saturating_mul(params.data_body_bytes) as f64;
    let per_sig = extra_bytes_per_signature(scheme, carriage) as f64;
    if per_sig == 0.0 {
        return 0.0;
    }
    extra_bytes / per_sig
}

/// Wire bytes per data shred per slot implied by a bandwidth figure.
pub fn implied_bytes_per_shred(mbps: f64, data_shreds: u64, slot_ms: u64) -> f64 {
    if data_shreds == 0 {
        return 0.0;
    }
    mbps * 1_000_000.0 * (slot_ms as f64 / 1000.0) / 8.0 / data_shreds as f64
}

#[cfg(test)]
mod tests {
    #![allow(clippy::arithmetic_side_effects)]
    use super::*;

    fn p() -> BlockParams {
        BlockParams::user_figures()
    }

    #[test]
    fn default_is_measured_median() {
        let d = BlockParams::default();
        assert_eq!(d, BlockParams::measured_median());
        assert_eq!(d.baseline_data_shreds, 552);
        assert_eq!(d.signatures_per_block, 490);
        assert_eq!(d.slot_ms, 200);
        let p90 = BlockParams::measured_p90();
        assert_eq!(
            (p90.baseline_data_shreds, p90.signatures_per_block),
            (1035, 728)
        );
    }

    #[test]
    fn entry_estimator() {
        assert_eq!(estimate_data_shreds(963, 0, 1), 1);
        assert_eq!(estimate_data_shreds(963 - 48, 1, 1), 1);
        assert_eq!(estimate_data_shreds(963 - 47, 1, 1), 2);
        assert_eq!(estimate_data_shreds(10_000, 64, 64), 11);
        assert_eq!(
            estimate_data_shreds(10_000, 64, 0),
            estimate_data_shreds(10_000, 64, 1)
        );
    }

    #[test]
    fn measured_median_scenarios() {
        let m = BlockParams::measured_median();
        let b = baseline(&m);
        // 552 * 2431 B * 8 / 0.2 s = 53.68 Mbps.
        assert!((b.ingress_mbps - 53.6765).abs() < 0.001);
        let slh = estimate(&m, SLH_DSA_128S, Carriage::ReplaceInlineKey, FULL_BPS);
        assert_eq!(slh.extra_bytes, 490 * 7792);
        let ten = estimate(&m, FALCON_512, Carriage::HybridKeyRef, 1000);
        assert_eq!(ten.extra_bytes, 34_398);
        assert_eq!(ten.data_shreds, 552 + 36);
    }

    #[test]
    fn agave_layout_adds_up() {
        // 1203 = 88 headers + 963 body + 32 chained root + 6 * 20 proof.
        assert_eq!(88 + agave::DATA_SHRED_BODY_BYTES + 32 + 6 * 20, 1203);
        assert_eq!(agave::DATA_SHRED_WIRE_BYTES, 1203);
        assert_eq!(
            agave::DATA_SHRED_BODY_BYTES - agave::DATA_SHRED_BODY_BYTES_RESIGNED,
            64
        );
        assert_eq!(agave::CODE_SHRED_WIRE_BYTES, 1232 - 4);
        assert_eq!(
            agave::DATA_SHREDS_PER_FEC_SET,
            agave::CODE_SHREDS_PER_FEC_SET
        );
    }

    #[test]
    fn baseline_bandwidth() {
        let b = baseline(&p());
        assert_eq!(b.data_shreds, 685);
        assert_eq!(b.coding_shreds, 685);
        // 685 * (1203 + 1228) * 8 / 0.4 s = 33.30 Mbps.
        assert!((b.ingress_mbps - 33.3047).abs() < 0.001);
        assert!((b.ingress_plus_retransmit_mbps - 66.6094).abs() < 0.001);
    }

    #[test]
    fn reproduces_user_shred_counts() {
        let ml = estimate(&p(), ML_DSA_44, Carriage::ReplaceInlineKey, FULL_BPS);
        let slh = estimate(&p(), SLH_DSA_128S, Carriage::ReplaceInlineKey, FULL_BPS);
        assert_eq!(ml.data_shreds, 2604);
        assert_eq!(slh.data_shreds, 4796);
        for (got, want) in [
            (ml.data_shreds, user_figures::ML_DSA_44_SHREDS),
            (slh.data_shreds, user_figures::SLH_DSA_128S_SHREDS),
        ] {
            let err = (got as f64 - want as f64).abs() / want as f64;
            assert!(err < 0.01, "{got} vs {want}");
        }
    }

    #[test]
    fn fitted_signature_count_is_consistent() {
        let a = implied_signatures(
            &p(),
            ML_DSA_44,
            Carriage::ReplaceInlineKey,
            user_figures::ML_DSA_44_SHREDS,
        );
        let b = implied_signatures(
            &p(),
            SLH_DSA_128S,
            Carriage::ReplaceInlineKey,
            user_figures::SLH_DSA_128S_SHREDS,
        );
        assert!((a - 507.2).abs() < 0.5, "{a}");
        assert!((b - 508.6).abs() < 0.5, "{b}");
        assert!((FITTED_SIGNATURES_PER_BLOCK as f64 - (a + b) / 2.0).abs() < 1.0);
    }

    #[test]
    fn user_mbps_imply_about_4_4_kb_per_shred() {
        for (mbps, shreds) in [
            (user_figures::TODAY_MBPS, user_figures::BASELINE_SHREDS),
            (
                user_figures::SLH_DSA_128S_MBPS,
                user_figures::SLH_DSA_128S_SHREDS,
            ),
            (user_figures::SHRED_LIMIT_MBPS, user_figures::SHRED_LIMIT),
        ] {
            let b = implied_bytes_per_shred(mbps, shreds, LEGACY_SLOT_MS);
            assert!((4300.0..4500.0).contains(&b), "{b}");
        }
    }

    #[test]
    fn falcon_is_smallest_pq_and_key_ref_helps() {
        let sizes: Vec<u64> = PQ_SCHEMES
            .iter()
            .map(|s| extra_bytes_per_signature(*s, Carriage::ReplaceInlineKey))
            .collect();
        assert_eq!(sizes, vec![1467, 3636, 7792, 17024]);
        assert_eq!(
            extra_bytes_per_signature(FALCON_512, Carriage::ReplaceKeyRef),
            602
        );
        // Key refs change nothing for SLH-DSA: its key is already 32 bytes.
        assert_eq!(
            extra_bytes_per_signature(SLH_DSA_128S, Carriage::ReplaceKeyRef),
            extra_bytes_per_signature(SLH_DSA_128S, Carriage::ReplaceInlineKey)
        );
        assert_eq!(
            extra_bytes_per_signature(FALCON_512, Carriage::HybridInlineKey),
            1567
        );
        assert_eq!(
            extra_bytes_per_signature(FALCON_512, Carriage::HybridKeyRef),
            702
        );
        assert_eq!(
            extra_bytes_per_signature(FALCON_512, Carriage::HybridOutOfBand),
            68
        );
    }

    #[test]
    fn bunker_fraction_scales_linearly() {
        let zero = estimate(&p(), FALCON_512, Carriage::HybridKeyRef, 0);
        assert_eq!(zero.extra_bytes, 0);
        assert_eq!(zero.data_shreds, 685);
        // 1 % of 508 signatures * 702 bytes = 3,566 bytes.
        let one = estimate(&p(), FALCON_512, Carriage::HybridKeyRef, 100);
        assert_eq!(one.extra_bytes, 3566);
        assert_eq!(one.data_shreds, 685 + 4);
        let ten = estimate(&p(), FALCON_512, Carriage::HybridKeyRef, 1000);
        assert_eq!(ten.extra_bytes, 35_661);
        // Clamped above 100 %.
        assert_eq!(
            estimate(&p(), FALCON_512, Carriage::HybridKeyRef, 50_000),
            estimate(&p(), FALCON_512, Carriage::HybridKeyRef, FULL_BPS)
        );
    }

    #[test]
    fn key_ref_saves_865_bytes_per_falcon_signature() {
        let saved = bytes_saved(
            &p(),
            FALCON_512,
            Carriage::HybridInlineKey,
            Carriage::HybridKeyRef,
            FULL_BPS,
        );
        assert_eq!(saved, 508 * 865);
    }

    #[test]
    fn shred_caps() {
        let user_cap = estimate_for_shreds(user_figures::SHRED_LIMIT, 0, LEGACY_SLOT_MS);
        assert!((user_cap.ingress_mbps - 796.59).abs() < 0.01);
        assert!(!user_cap.exceeds_agave_cap);
        let agave_cap = estimate_for_shreds(agave::MAX_DATA_SHREDS_PER_SLOT, 0, SLOT_MS);
        assert!(!agave_cap.exceeds_agave_cap);
        assert!(
            estimate_for_shreds(agave::MAX_DATA_SHREDS_PER_SLOT + 1, 0, SLOT_MS).exceeds_agave_cap
        );
        let slh_f = estimate(&p(), SLH_DSA_128F, Carriage::ReplaceInlineKey, FULL_BPS);
        assert_eq!(slh_f.data_shreds, 9666);
    }

    #[test]
    fn zero_guards() {
        assert_eq!(div_ceil(5, 0), 0);
        assert_eq!(ingress_mbps(10, 0), 0.0);
        assert_eq!(implied_bytes_per_shred(1.0, 0, 400), 0.0);
    }
}
