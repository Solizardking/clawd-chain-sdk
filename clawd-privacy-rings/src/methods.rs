//! Method markers tying a method name to its params and result types.

use {
    crate::types::*,
    serde::{de::DeserializeOwned, Serialize},
};

/// A Privacy Rings JSON-RPC method.
pub trait Method {
    /// Method name; also the final URL path segment.
    const NAME: &'static str;
    type Params: Serialize;
    type Result: DeserializeOwned;
    /// Client-side parameter checks mirroring the OpenAPI bounds.
    fn validate(params: &Self::Params) -> Result<(), crate::SprError>;
}

macro_rules! method {
    ($ty:ident, $name:literal, $params:ty, $result:ty) => {
        #[doc = concat!("`", $name, "`")]
        pub struct $ty;
        impl Method for $ty {
            const NAME: &'static str = $name;
            type Params = $params;
            type Result = $result;
            fn validate(params: &Self::Params) -> Result<(), crate::SprError> {
                params.validate()
            }
        }
    };
}

method!(
    GetEncryptedUtxosByTags,
    "getEncryptedUtxosByTags",
    GetEncryptedUtxosByTagsParams,
    Page<EncryptedUtxoGroup>
);
method!(
    GetShieldedTransactionsByTags,
    "getShieldedTransactionsByTags",
    GetShieldedTransactionsByTagsParams,
    Page<ShieldedTransactionGroup>
);
method!(
    GetShieldedTransactionsByNullifiers,
    "getShieldedTransactionsByNullifiers",
    GetShieldedTransactionsByNullifiersParams,
    Page<ShieldedTransactionGroup>
);
method!(
    GetMerkleProofs,
    "getMerkleProofs",
    TreeLeavesParams,
    Proofs<MerkleProof>
);
method!(
    GetNonInclusionProofs,
    "getNonInclusionProofs",
    TreeLeavesParams,
    Proofs<NonInclusionProof>
);
method!(
    GetUserRecords,
    "getUserRecords",
    GetUserRecordsParams,
    UserRecords
);

/// `getShieldedTransactionsBySignature`
pub struct GetShieldedTransactionsBySignature;
impl Method for GetShieldedTransactionsBySignature {
    const NAME: &'static str = "getShieldedTransactionsBySignature";
    type Params = GetShieldedTransactionsBySignatureParams;
    type Result = ShieldedTransactionsBySignature;
    fn validate(_: &Self::Params) -> Result<(), crate::SprError> {
        Ok(())
    }
}

/// Every method name in the 0.51.2 reference (excluding
/// `getNullifierQueueElements`, listed in the docs index but without a
/// published reference page when this was written).
pub const METHOD_NAMES: [&str; 7] = [
    GetEncryptedUtxosByTags::NAME,
    GetShieldedTransactionsByTags::NAME,
    GetShieldedTransactionsBySignature::NAME,
    GetShieldedTransactionsByNullifiers::NAME,
    GetMerkleProofs::NAME,
    GetNonInclusionProofs::NAME,
    GetUserRecords::NAME,
];
