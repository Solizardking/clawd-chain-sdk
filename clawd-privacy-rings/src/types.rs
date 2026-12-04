//! Request parameter and result types, field-for-field with OpenAPI 0.51.2.
//! Unknown response fields are ignored for forward compatibility.

use {
    crate::{encoding::*, SprError, MAX_ITEMS, MAX_OWNERS, MAX_PAGE_LIMIT},
    serde_derive::{Deserialize, Serialize},
};

// ---------- shared ----------

/// Slot bounds; supplied bounds combine with AND.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotFilter {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub gt: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub gte: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub lt: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub lte: Option<u64>,
}

/// History filters.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryFilters {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub slot: Option<SlotFilter>,
}

impl HistoryFilters {
    /// Resume an uncapped, caught-up read after `slot` (`slot.gt`).
    pub fn after_slot(slot: u64) -> Self {
        Self {
            slot: Some(SlotFilter {
                gt: Some(slot),
                ..Default::default()
            }),
        }
    }

    /// Restrict to one slot (`gte = lte = slot`).
    pub fn at_slot(slot: u64) -> Self {
        Self {
            slot: Some(SlotFilter {
                gte: Some(slot),
                lte: Some(slot),
                ..Default::default()
            }),
        }
    }
}

/// `context` of every result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    /// Highest Solana slot persisted by the indexer.
    pub slot: u64,
    /// Unix seconds.
    pub block_time: i64,
}

/// One page of a paginated history read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub context: Context,
    pub data: Vec<T>,
    /// `None` when no more results match.
    pub pagination_token: Option<String>,
    /// Newest unpaused state tree id; omitted when unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tree_id: Option<u16>,
}

fn check_limit(limit: Option<u32>) -> Result<(), SprError> {
    match limit {
        Some(l) if l == 0 || l > MAX_PAGE_LIMIT => Err(SprError::InvalidParams(format!(
            "limit must be 1..={MAX_PAGE_LIMIT}, got {l}"
        ))),
        _ => Ok(()),
    }
}

fn check_count(name: &str, n: usize, min: usize, max: usize) -> Result<(), SprError> {
    if n < min || n > max {
        Err(SprError::InvalidParams(format!(
            "{name} must have {min}..={max} items, got {n}"
        )))
    } else {
        Ok(())
    }
}

/// Params that carry a continuation token.
pub trait Paginated {
    fn set_pagination_token(&mut self, token: Option<String>);
}

// ---------- outputs ----------

/// Output commitment location.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RingsOutputContext {
    /// Output commitment.
    pub hash: Hash32,
    /// Deprecated: state tree account; prefer `tree_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<Hash32>,
    /// Raw tree id the commitment is hashed under.
    pub tree_id: u16,
    pub leaf_index: u64,
}

/// One encrypted output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RingsOutputSlot {
    pub view_tag: Hash32,
    pub output_context: RingsOutputContext,
    /// Ciphertext.
    pub payload: Base64Bytes,
}

/// A data slot bound to no output commitment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RingsMessage {
    pub view_tag: Hash32,
    pub payload: Base64Bytes,
}

// ---------- getEncryptedUtxosByTags ----------

/// Params for `getEncryptedUtxosByTags`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetEncryptedUtxosByTagsParams {
    /// View tags (≤ 1,000). Empty requires `ring_program_id`.
    pub tags: Vec<Hash32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ring_program_id: Option<Hash32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub filters: Option<HistoryFilters>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub min_context_slot: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pagination_token: Option<String>,
}

impl GetEncryptedUtxosByTagsParams {
    pub fn validate(&self) -> Result<(), SprError> {
        check_count("tags", self.tags.len(), 0, MAX_ITEMS)?;
        if self.tags.is_empty() && self.ring_program_id.is_none() {
            return Err(SprError::InvalidParams(
                "empty tags requires ringProgramId".into(),
            ));
        }
        check_limit(self.limit)
    }
}

impl Paginated for GetEncryptedUtxosByTagsParams {
    fn set_pagination_token(&mut self, token: Option<String>) {
        self.pagination_token = token;
    }
}

/// A matching encrypted output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncryptedUtxoMatch {
    pub slot: u64,
    pub tx_signature: Sig64,
    #[serde(default)]
    pub tx_viewing_pk: Option<Base64Bytes>,
    /// Transaction-level AES salt shared by every output ciphertext.
    #[serde(default)]
    pub salt: Option<Base64Bytes>,
    pub output_slot: RingsOutputSlot,
}

/// All matching outputs of one Solana transaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedUtxoGroup {
    pub slot: u64,
    pub signature: Sig64,
    pub outputs: Vec<EncryptedUtxoMatch>,
}

// ---------- shielded transactions ----------

/// Params for `getShieldedTransactionsByTags`.
pub type GetShieldedTransactionsByTagsParams = GetEncryptedUtxosByTagsParams;

/// A shielded transaction event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShieldedTransaction {
    pub slot: u64,
    pub tx_signature: Sig64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_index: Option<u16>,
    #[serde(default)]
    pub tx_viewing_pk: Option<Base64Bytes>,
    #[serde(default)]
    pub salt: Option<Base64Bytes>,
    pub output_slots: Vec<RingsOutputSlot>,
    pub messages: Vec<RingsMessage>,
    pub nullifiers: Vec<Hash32>,
    /// True when at least one output is proofless.
    pub proofless: bool,
    /// The ring's config account; omitted when no ring authorized the tx.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring_config: Option<Hash32>,
    /// The ring's program; omitted when unknown or not indexed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring_program_id: Option<Hash32>,
}

/// All matching events of one Solana transaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShieldedTransactionGroup {
    pub slot: u64,
    pub signature: Sig64,
    pub events: Vec<ShieldedTransaction>,
}

/// Params for `getShieldedTransactionsBySignature`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetShieldedTransactionsBySignatureParams {
    pub tx_signature: Sig64,
}

/// An event with its index in the transaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedShieldedTransaction {
    pub event_index: u16,
    pub transaction: ShieldedTransaction,
}

/// Result of `getShieldedTransactionsBySignature`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShieldedTransactionsBySignature {
    pub context: Context,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tree_id: Option<u16>,
    pub transactions: Vec<IndexedShieldedTransaction>,
}

/// Params for `getShieldedTransactionsByNullifiers`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetShieldedTransactionsByNullifiersParams {
    /// 1..=1,000 nullifiers.
    pub nullifiers: Vec<Hash32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub filters: Option<HistoryFilters>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub min_context_slot: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pagination_token: Option<String>,
}

impl GetShieldedTransactionsByNullifiersParams {
    pub fn validate(&self) -> Result<(), SprError> {
        check_count("nullifiers", self.nullifiers.len(), 1, MAX_ITEMS)?;
        check_limit(self.limit)
    }
}

impl Paginated for GetShieldedTransactionsByNullifiersParams {
    fn set_pagination_token(&mut self, token: Option<String>) {
        self.pagination_token = token;
    }
}

// ---------- proofs ----------

/// Params for `getMerkleProofs` and `getNonInclusionProofs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeLeavesParams {
    /// State (or nullifier) tree account.
    pub tree_account: Hash32,
    /// 1..=1,000 base58 32-byte BN254 scalar field elements.
    pub leaves: Vec<Hash32>,
}

impl TreeLeavesParams {
    pub fn validate(&self) -> Result<(), SprError> {
        check_count("leaves", self.leaves.len(), 1, MAX_ITEMS)
    }
}

/// Tree identity in a proof.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MerkleContext {
    pub tree: Hash32,
    pub tree_type: u16,
}

/// Inclusion proof.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MerkleProof {
    pub leaf: Hash32,
    pub leaf_index: u64,
    pub merkle_context: MerkleContext,
    pub path: Vec<Hash32>,
    pub root: Hash32,
    pub root_index: u16,
    pub root_seq: u64,
}

/// Non-inclusion proof (indexed Merkle tree low/high elements).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NonInclusionProof {
    pub leaf: Hash32,
    pub low_element: Hash32,
    pub low_element_index: u64,
    pub high_element: Hash32,
    pub high_element_index: u64,
    pub merkle_context: MerkleContext,
    pub path: Vec<Hash32>,
    pub root: Hash32,
    pub root_index: u16,
    pub root_seq: u64,
}

/// Result of `getMerkleProofs` / `getNonInclusionProofs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proofs<T> {
    pub context: Context,
    pub proofs: Vec<T>,
}

// ---------- registry ----------

/// Params for `getUserRecords`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GetUserRecordsParams {
    /// 1..=100 owners.
    pub owners: Vec<Hash32>,
}

impl GetUserRecordsParams {
    pub fn validate(&self) -> Result<(), SprError> {
        check_count("owners", self.owners.len(), 1, MAX_OWNERS)
    }
}

/// A public shielded-address registration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserRecord {
    pub owner: Hash32,
    pub nullifier_pubkey: Hash32,
    pub viewing_pubkey: Base64Bytes,
    pub merge_encryption: u8,
}

/// Result of `getUserRecords`; `None` entries for unregistered owners.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserRecords {
    pub context: Context,
    pub records: Vec<Option<UserRecord>>,
}
