//! Errors raised by the Clawd Anchor layer. Codes start at 7700 so they do
//! not collide with a program's own `#[error_code]` (6000+).

use anchor_lang::prelude::*;

#[error_code(offset = 7700)]
pub enum ClawdAnchorError {
    #[msg("PQ signer did not sign the transaction")]
    PqSignerMissingSignature,
    #[msg("PQ record is not the registry PDA for this signer")]
    PqRecordAddressMismatch,
    #[msg("PQ record authority does not match the signer")]
    PqAuthorityMismatch,
    #[msg("PQ record does not commit to a key of the required scheme")]
    PqSchemeNotRegistered,
    #[msg("PQ record account data is malformed")]
    PqRecordMalformed,
    #[msg("PQ key inclusion proof does not match the record commitment")]
    PqInclusionProofInvalid,
    #[msg("Unknown or non-registrable PQ scheme id")]
    PqUnknownScheme,
}
