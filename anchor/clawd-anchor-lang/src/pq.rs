//! Post-quantum signer support backed by the Clawd Chain PQ key registry.
//!
//! The registry keeps one 120-byte record per Ed25519 authority at
//! `PDA(["pq-key-registry", authority], PQ_REGISTRY_ID)`, committing to up to
//! eight PQ public keys (Falcon/FN-DSA-512, SLH-DSA-128s, ML-DSA-44). The
//! wire format and checks come from `clawd-pq-key-registry-interface`.
//!
//! ```ignore
//! #[derive(Accounts)]
//! pub struct Guarded<'info> {
//!     // signer + its registry record, address and authority checked
//!     pub pq: PqSigner<'info>,
//! }
//!
//! // or spelled out, with a scheme requirement in the constraint:
//! #[account(
//!     seeds = [PQ_RECORD_SEED, owner.key().as_ref()], bump,
//!     seeds::program = PQ_REGISTRY_ID,
//!     constraint = pq_record.authority == owner.key() @ ClawdAnchorError::PqAuthorityMismatch,
//!     constraint = pq_record.has_scheme(SchemeId::FN_DSA_512) @ ClawdAnchorError::PqSchemeNotRegistered,
//! )]
//! pub pq_record: Account<'info, PqKeyRecord>,
//! ```

use {
    crate::error::ClawdAnchorError,
    anchor_lang::prelude::*,
    clawd_pq_key_registry_interface::{
        self as iface, commitment::InclusionProof, state::RegistryRecord, PqPublicKey,
    },
};

pub use iface::{SchemeId, MAX_KEYS};

/// PQ key registry program id on Clawd Chain.
pub const PQ_REGISTRY_ID: Pubkey = pubkey!("ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD");

/// Record PDA seed prefix: `[PQ_RECORD_SEED, authority]`.
pub const PQ_RECORD_SEED: &[u8] = iface::RECORD_SEED;

/// Marker for `Program<'info, PqKeyRegistry>` (CPI target).
#[derive(Clone)]
pub struct PqKeyRegistry;

impl Id for PqKeyRegistry {
    fn id() -> Pubkey {
        PQ_REGISTRY_ID
    }
}

/// Registry record address for an Ed25519 authority.
pub fn pq_record_address(authority: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[PQ_RECORD_SEED, authority.as_ref()], &PQ_REGISTRY_ID)
}

/// Anchor account type for a PQ key registry record. Read-only: the record
/// is owned by the registry program, so `Account<PqKeyRecord>` checks the
/// owner and decodes, and never writes it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PqKeyRecord {
    pub authority: Pubkey,
    pub commitment: [u8; 32],
    /// Scheme ids, strictly ascending.
    pub schemes: Vec<u16>,
    pub deposit_lamports: u64,
    pub registered_slot: u64,
    pub updated_slot: u64,
}

impl PqKeyRecord {
    pub const LEN: usize = RegistryRecord::LEN;
    pub const DISCRIMINATOR_BYTES: [u8; 8] = RegistryRecord::DISCRIMINATOR;

    /// Decodes a raw 120-byte record.
    pub fn decode(data: &[u8]) -> Result<Self> {
        let r = RegistryRecord::unpack(data).map_err(|_| ClawdAnchorError::PqRecordMalformed)?;
        Ok(Self {
            authority: Pubkey::new_from_array(r.authority),
            commitment: r.commitment,
            schemes: r.schemes.iter().map(|s| s.0).collect(),
            deposit_lamports: r.deposit_lamports,
            registered_slot: r.registered_slot,
            updated_slot: r.updated_slot,
        })
    }

    /// True if the record commits to a key of `scheme`.
    pub fn has_scheme(&self, scheme: SchemeId) -> bool {
        self.schemes.contains(&scheme.0)
    }

    /// True if the record commits to a key of every scheme in `schemes`.
    pub fn has_all_schemes(&self, schemes: &[SchemeId]) -> bool {
        schemes.iter().all(|s| self.has_scheme(*s))
    }

    /// Verifies that `key` (scheme + raw public key bytes) is one of the
    /// keys committed in this record, given an inclusion proof in the SDK
    /// wire encoding (`index || key_count || n || n*(side || sibling)`).
    pub fn verify_key(&self, scheme: SchemeId, key: &[u8], proof: &[u8]) -> bool {
        let Ok(proof) = InclusionProof::from_bytes(proof) else {
            return false;
        };
        if proof.key_count as usize != self.schemes.len() {
            return false;
        }
        iface::verify_inclusion(
            &self.authority.to_bytes(),
            &self.commitment,
            &PqPublicKey {
                scheme,
                key: key.to_vec(),
            },
            &proof,
        )
    }
}

impl AccountDeserialize for PqKeyRecord {
    fn try_deserialize(buf: &mut &[u8]) -> Result<Self> {
        if buf.len() < 8 || buf[..8] != Self::DISCRIMINATOR_BYTES {
            return Err(ErrorCode::AccountDiscriminatorMismatch.into());
        }
        Self::try_deserialize_unchecked(buf)
    }

    fn try_deserialize_unchecked(buf: &mut &[u8]) -> Result<Self> {
        let rec = Self::decode(buf)?;
        *buf = &buf[buf.len()..];
        Ok(rec)
    }
}

/// No-op: the registry program owns the record; this layer never writes it.
impl AccountSerialize for PqKeyRecord {}

impl Owner for PqKeyRecord {
    fn owner() -> Pubkey {
        PQ_REGISTRY_ID
    }
}

impl Discriminator for PqKeyRecord {
    const DISCRIMINATOR: &'static [u8] = &RegistryRecord::DISCRIMINATOR;
}

#[cfg(feature = "idl-build")]
impl anchor_lang::IdlBuild for PqKeyRecord {}

/// A transaction signer together with its PQ key registry record. Use as a
/// composite field: `pub pq: PqSigner<'info>`. Checks: `authority` signed,
/// `record` is owned by the registry, is the authority's PDA, decodes, and
/// names `authority`. Add a scheme requirement with [`require_scheme`].
#[derive(Accounts)]
pub struct PqSigner<'info> {
    pub authority: Signer<'info>,
    #[account(
        seeds = [PQ_RECORD_SEED, authority.key().as_ref()],
        bump,
        seeds::program = PQ_REGISTRY_ID,
        constraint = record.authority == authority.key() @ ClawdAnchorError::PqAuthorityMismatch,
    )]
    pub record: Account<'info, PqKeyRecord>,
}

impl PqSigner<'_> {
    /// Requires a committed key of `scheme`.
    pub fn require_scheme(&self, scheme: SchemeId) -> Result<()> {
        require_scheme(&self.record, scheme)
    }
}

/// Requires that `record` commits to a key of `scheme`.
pub fn require_scheme(record: &PqKeyRecord, scheme: SchemeId) -> Result<()> {
    if !scheme.is_registrable() {
        return err!(ClawdAnchorError::PqUnknownScheme);
    }
    require!(
        record.has_scheme(scheme),
        ClawdAnchorError::PqSchemeNotRegistered
    );
    Ok(())
}

/// The full PQ-signer check as a function, for programs that take raw
/// `AccountInfo`s or `remaining_accounts`: `signer` signed, `record` is the
/// registry PDA for `signer`, owned by the registry, decodes, names
/// `signer`, and (if given) commits to `scheme`. Returns the decoded record.
pub fn require_pq_signer(
    signer: &AccountInfo,
    record: &AccountInfo,
    scheme: Option<SchemeId>,
) -> Result<PqKeyRecord> {
    require!(signer.is_signer, ClawdAnchorError::PqSignerMissingSignature);
    require_keys_eq!(
        *record.key,
        pq_record_address(signer.key).0,
        ClawdAnchorError::PqRecordAddressMismatch
    );
    if *record.owner != PQ_REGISTRY_ID {
        return Err(Error::from(ErrorCode::AccountOwnedByWrongProgram)
            .with_pubkeys((*record.owner, PQ_REGISTRY_ID)));
    }
    let rec = PqKeyRecord::decode(&record.try_borrow_data()?)?;
    require_keys_eq!(
        rec.authority,
        *signer.key,
        ClawdAnchorError::PqAuthorityMismatch
    );
    if let Some(s) = scheme {
        require_scheme(&rec, s)?;
    }
    Ok(rec)
}

/// Instruction builders for the registry (for CPI with `invoke` or for
/// off-chain clients using Anchor's types). Accounts: `[authority (signer,
/// writable), record (writable), system_program]`.
pub mod instruction {
    use {
        super::*,
        anchor_lang::solana_program::instruction::{AccountMeta, Instruction},
        iface::instruction::RegistryInstruction,
    };

    fn build(authority: &Pubkey, data: Vec<u8>, with_system: bool) -> Instruction {
        let mut accounts = vec![
            AccountMeta::new(*authority, true),
            AccountMeta::new(pq_record_address(authority).0, false),
        ];
        if with_system {
            accounts.push(AccountMeta::new_readonly(
                anchor_lang::system_program::ID,
                false,
            ));
        }
        Instruction {
            program_id: PQ_REGISTRY_ID,
            accounts,
            data,
        }
    }

    fn pack(ix: RegistryInstruction) -> Result<Vec<u8>> {
        ix.pack()
            .map_err(|_| error!(ClawdAnchorError::PqUnknownScheme))
    }

    /// `Register`: creates the record; the authority pays the deposit.
    pub fn register(
        authority: &Pubkey,
        commitment: [u8; 32],
        schemes: Vec<SchemeId>,
    ) -> Result<Instruction> {
        let data = pack(RegistryInstruction::Register {
            commitment,
            schemes,
        })?;
        Ok(build(authority, data, true))
    }

    /// `Replace`: overwrites commitment and scheme list.
    pub fn replace(
        authority: &Pubkey,
        commitment: [u8; 32],
        schemes: Vec<SchemeId>,
    ) -> Result<Instruction> {
        let data = pack(RegistryInstruction::Replace {
            commitment,
            schemes,
        })?;
        Ok(build(authority, data, false))
    }

    /// `Remove`: closes the record and refunds its lamports.
    pub fn remove(authority: &Pubkey) -> Instruction {
        build(authority, vec![2], false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_pda_matches_sdk() {
        let auth = Pubkey::new_from_array([0x11; 32]);
        let (pda, bump) = pq_record_address(&auth);
        // vectors/pq-key-registry-v1.json case "one-slh-dsa-key"
        assert_eq!(
            pda.to_string(),
            "DEwo3fVboBeJe3g9vAmp84HEn7xguh7vT2WjiSq4kLsJ"
        );
        assert_eq!(bump, 252);
        let (sdk_pda, _) = iface::find_record_address(&iface::PROGRAM_ID.to_bytes().into());
        let _ = sdk_pda;
    }

    #[test]
    fn decode_and_verify_vector() {
        let v: &str = include_str!("../../../vectors/pq-key-registry-v1.json");
        let rec_hex = v
            .split("\"bytes_hex\": \"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let bytes: Vec<u8> = (0..rec_hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&rec_hex[i..i + 2], 16).unwrap())
            .collect();
        let mut s = bytes.as_slice();
        let rec = PqKeyRecord::try_deserialize(&mut s).unwrap();
        assert_eq!(rec.authority, Pubkey::new_from_array([0x11; 32]));
        assert!(rec.has_scheme(SchemeId::SLH_DSA_SHA2_128S));
        assert!(!rec.has_scheme(SchemeId::FN_DSA_512));
        let key: Vec<u8> = (0..32u32).map(|i| ((0xa1 + 7 * i) % 256) as u8).collect();
        assert!(rec.verify_key(SchemeId::SLH_DSA_SHA2_128S, &key, &[0, 1, 0]));
        let mut bad = key.clone();
        bad[0] ^= 1;
        assert!(!rec.verify_key(SchemeId::SLH_DSA_SHA2_128S, &bad, &[0, 1, 0]));
        let mut wrong = bytes.clone();
        wrong[0] = b'X';
        assert!(PqKeyRecord::try_deserialize(&mut wrong.as_slice()).is_err());
    }

    #[test]
    fn register_ix_matches_vector() {
        let auth = Pubkey::new_from_array([0x11; 32]);
        let mut c = [0u8; 32];
        let h = "b7854328b0c41dc73186fcae8eb7ea6c5d2d27e220ac2f2f893f599ced275c39";
        for i in 0..32 {
            c[i] = u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap();
        }
        let ix = instruction::register(&auth, c, vec![SchemeId::SLH_DSA_SHA2_128S]).unwrap();
        let hex: String = ix.data.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, format!("00{h}011000"));
        assert_eq!(ix.program_id, PQ_REGISTRY_ID);
        assert_eq!(ix.accounts.len(), 3);
        assert_eq!(instruction::remove(&auth).data, vec![2]);
    }
}
