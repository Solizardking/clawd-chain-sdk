//! Bandwidth-minimizing Bunker Mode envelope. RESEARCH, UNAUDITED.
//!
//! Nothing on Clawd Chain or Solana verifies these envelopes today. This
//! module fixes an encoding so wallets, watchers and tests agree on bytes,
//! and so `clawd-pq-bandwidth` can count them. See `docs/PQ-BANDWIDTH.md`.
//!
//! Design choices, each aimed at fewer bytes on the shred path:
//!
//! * **PQ only where it matters.** [`BunkerPolicy`] decides per operation.
//!   Ordinary transactions stay Ed25519-only; only Bunker operations
//!   (opt-in, or at or above a value threshold) carry an envelope.
//! * **Smallest scheme first.** [`recommended_scheme`] prefers Falcon-512
//!   (666-byte signature) when built in, then SLH-DSA-SHA2-128s as the
//!   conservative hash-based fallback, then ML-DSA-44.
//! * **Keys by reference.** The envelope carries the 32-byte registry leaf
//!   hash of the PQ public key ([`key_ref`]), never the key. A verifier
//!   gets the full key elsewhere (a key directory, or the owner, once) and
//!   checks it against the reference and, optionally, against the
//!   owner's registry commitment with [`verify_key_in_registry`].
//! * **Optional out-of-band evidence.** [`Evidence::OutOfBand`] carries
//!   only a 32-byte hash binding the scheme, key reference, message and
//!   signature; the signature travels outside the transaction. Whoever
//!   relies on it must fetch and check it, so this moves trust to that
//!   party. It is a research option, not a recommendation.
//!
//! Wire format (all integers little-endian):
//!
//! ```text
//! version:u8 = 1 | kind:u8 | scheme:u16 | key_ref:[u8;32] | body
//! kind 0 (inline):      body = signature, exactly scheme.signature_len() bytes
//! kind 1 (out-of-band): body = evidence_hash:[u8;32]
//! ```
//!
//! The signed message is [`bunker_message`]: a domain tag plus the SHA-256
//! of the caller's transaction message bytes.

#![deny(
    clippy::arithmetic_side_effects,
    clippy::default_trait_access,
    clippy::manual_let_else,
    clippy::used_underscore_binding
)]

use {
    crate::{verify, PqError, PqSigner, SchemeId},
    clawd_pq_key_registry_interface::{
        commitment::{leaf_hash, verify_inclusion, InclusionProof},
        PqPublicKey,
    },
    sha2::{Digest, Sha256},
};

/// Envelope format version.
pub const ENVELOPE_VERSION: u8 = 1;
/// Version, kind and scheme id.
pub const ENVELOPE_HEADER_LEN: usize = 4;
/// Registry leaf hash length.
pub const KEY_REF_LEN: usize = 32;
/// Out-of-band evidence hash length.
pub const EVIDENCE_HASH_LEN: usize = 32;
/// Domain tag for [`bunker_message`].
pub const MESSAGE_TAG: &[u8] = b"clawd-bunker-v1:msg";
/// Domain tag for [`evidence_hash`].
pub const EVIDENCE_TAG: &[u8] = b"clawd-bunker-v1:evidence";

const KIND_INLINE: u8 = 0;
const KIND_OUT_OF_BAND: u8 = 1;

/// Scheme preference for Bunker operations, smallest signature first.
pub const SCHEME_PREFERENCE: [SchemeId; 3] = [
    SchemeId::FN_DSA_512,
    SchemeId::SLH_DSA_SHA2_128S,
    SchemeId::ML_DSA_44,
];

/// The first scheme in [`SCHEME_PREFERENCE`] compiled into this build.
pub fn recommended_scheme() -> Option<SchemeId> {
    let enabled = crate::enabled_schemes();
    SCHEME_PREFERENCE.into_iter().find(|s| enabled.contains(s))
}

/// Registry key reference: the 32-byte leaf hash of `key`, as committed by
/// `clawd-pq-key-registry-interface`.
pub fn key_ref(key: &PqPublicKey) -> [u8; 32] {
    leaf_hash(key)
}

/// The bytes a Bunker signer signs for `tx_message`.
pub fn bunker_message(tx_message: &[u8]) -> Vec<u8> {
    let digest: [u8; 32] = Sha256::digest(tx_message).into();
    let mut m = Vec::with_capacity(MESSAGE_TAG.len().saturating_add(32));
    m.extend_from_slice(MESSAGE_TAG);
    m.extend_from_slice(&digest);
    m
}

/// Hash binding a detached signature to its scheme, key and message.
pub fn evidence_hash(
    scheme: SchemeId,
    key_ref: &[u8; 32],
    tx_message: &[u8],
    signature: &[u8],
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(EVIDENCE_TAG);
    h.update(scheme.0.to_le_bytes());
    h.update(key_ref);
    h.update(Sha256::digest(tx_message));
    h.update((signature.len() as u32).to_le_bytes());
    h.update(signature);
    h.finalize().into()
}

/// What the envelope carries as PQ evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// The PQ signature itself.
    Inline(Vec<u8>),
    /// A hash of the detached signature (see [`evidence_hash`]).
    OutOfBand([u8; 32]),
}

/// A Bunker envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BunkerEnvelope {
    pub scheme: SchemeId,
    pub key_ref: [u8; 32],
    pub evidence: Evidence,
}

/// Envelope errors.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BunkerError {
    #[error("malformed envelope")]
    Malformed,
    #[error("unknown envelope version {0}")]
    Version(u8),
    #[error("scheme {0:#06x} has no fixed signature length")]
    UnknownScheme(u16),
    #[error("public key does not match the envelope's key reference or scheme")]
    KeyMismatch,
    #[error("detached signature does not match the evidence hash")]
    EvidenceMismatch,
    #[error("envelope kind does not match the verification call")]
    WrongKind,
    #[error(transparent)]
    Pq(#[from] PqError),
}

impl BunkerEnvelope {
    /// Signs `tx_message` and embeds the signature.
    pub fn sign_inline<S: PqSigner + ?Sized>(
        signer: &S,
        tx_message: &[u8],
    ) -> Result<Self, BunkerError> {
        let signature = signer.sign(&bunker_message(tx_message))?;
        Ok(Self {
            scheme: signer.scheme(),
            key_ref: key_ref(&signer.registry_key()),
            evidence: Evidence::Inline(signature),
        })
    }

    /// Signs `tx_message` and returns an envelope carrying only the
    /// evidence hash, plus the detached signature to deliver separately.
    pub fn sign_out_of_band<S: PqSigner + ?Sized>(
        signer: &S,
        tx_message: &[u8],
    ) -> Result<(Self, Vec<u8>), BunkerError> {
        let signature = signer.sign(&bunker_message(tx_message))?;
        let kr = key_ref(&signer.registry_key());
        let hash = evidence_hash(signer.scheme(), &kr, tx_message, &signature);
        Ok((
            Self {
                scheme: signer.scheme(),
                key_ref: kr,
                evidence: Evidence::OutOfBand(hash),
            },
            signature,
        ))
    }

    /// Encoded length in bytes.
    pub fn wire_len(&self) -> usize {
        let body = match &self.evidence {
            Evidence::Inline(sig) => sig.len(),
            Evidence::OutOfBand(_) => EVIDENCE_HASH_LEN,
        };
        ENVELOPE_HEADER_LEN
            .saturating_add(KEY_REF_LEN)
            .saturating_add(body)
    }

    /// Encodes the envelope. Fails if an inline signature has the wrong
    /// length for its scheme.
    pub fn to_bytes(&self) -> Result<Vec<u8>, BunkerError> {
        let mut v = Vec::with_capacity(self.wire_len());
        v.push(ENVELOPE_VERSION);
        match &self.evidence {
            Evidence::Inline(sig) => {
                let want = self
                    .scheme
                    .signature_len()
                    .ok_or(BunkerError::UnknownScheme(self.scheme.0))?;
                if sig.len() != want {
                    return Err(BunkerError::Malformed);
                }
                v.push(KIND_INLINE);
                v.extend_from_slice(&self.scheme.0.to_le_bytes());
                v.extend_from_slice(&self.key_ref);
                v.extend_from_slice(sig);
            }
            Evidence::OutOfBand(hash) => {
                v.push(KIND_OUT_OF_BAND);
                v.extend_from_slice(&self.scheme.0.to_le_bytes());
                v.extend_from_slice(&self.key_ref);
                v.extend_from_slice(hash);
            }
        }
        Ok(v)
    }

    /// Decodes [`Self::to_bytes`]. Rejects trailing bytes.
    pub fn from_bytes(b: &[u8]) -> Result<Self, BunkerError> {
        let (header, rest) = b
            .split_first_chunk::<ENVELOPE_HEADER_LEN>()
            .ok_or(BunkerError::Malformed)?;
        let [version, kind, s0, s1] = *header;
        if version != ENVELOPE_VERSION {
            return Err(BunkerError::Version(version));
        }
        let scheme = SchemeId(u16::from_le_bytes([s0, s1]));
        let (kr, body) = rest
            .split_first_chunk::<KEY_REF_LEN>()
            .ok_or(BunkerError::Malformed)?;
        let evidence = match kind {
            KIND_INLINE => {
                let want = scheme
                    .signature_len()
                    .ok_or(BunkerError::UnknownScheme(scheme.0))?;
                if body.len() != want {
                    return Err(BunkerError::Malformed);
                }
                Evidence::Inline(body.to_vec())
            }
            KIND_OUT_OF_BAND => {
                let hash: [u8; EVIDENCE_HASH_LEN] =
                    body.try_into().map_err(|_| BunkerError::Malformed)?;
                if scheme.signature_len().is_none() {
                    return Err(BunkerError::UnknownScheme(scheme.0));
                }
                Evidence::OutOfBand(hash)
            }
            _ => return Err(BunkerError::Malformed),
        };
        Ok(Self {
            scheme,
            key_ref: *kr,
            evidence,
        })
    }

    fn check_key(&self, key: &PqPublicKey) -> Result<(), BunkerError> {
        if key.scheme != self.scheme || key_ref(key) != self.key_ref {
            return Err(BunkerError::KeyMismatch);
        }
        Ok(())
    }

    /// Verifies an inline envelope against the resolved public key.
    pub fn verify_inline(&self, key: &PqPublicKey, tx_message: &[u8]) -> Result<(), BunkerError> {
        let Evidence::Inline(sig) = &self.evidence else {
            return Err(BunkerError::WrongKind);
        };
        self.check_key(key)?;
        verify(self.scheme, &key.key, &bunker_message(tx_message), sig)?;
        Ok(())
    }

    /// Verifies an out-of-band envelope: the detached signature must hash
    /// to the envelope's evidence hash and verify under the resolved key.
    pub fn verify_out_of_band(
        &self,
        key: &PqPublicKey,
        tx_message: &[u8],
        detached_signature: &[u8],
    ) -> Result<(), BunkerError> {
        let Evidence::OutOfBand(hash) = &self.evidence else {
            return Err(BunkerError::WrongKind);
        };
        self.check_key(key)?;
        if evidence_hash(self.scheme, &self.key_ref, tx_message, detached_signature) != *hash {
            return Err(BunkerError::EvidenceMismatch);
        }
        verify(
            self.scheme,
            &key.key,
            &bunker_message(tx_message),
            detached_signature,
        )?;
        Ok(())
    }
}

/// Checks that a resolved key is committed in the owner's registry record
/// (`authority`, `commitment`) and matches the envelope's key reference.
pub fn verify_key_in_registry(
    envelope: &BunkerEnvelope,
    authority: &[u8; 32],
    commitment: &[u8; 32],
    key: &PqPublicKey,
    proof: &InclusionProof,
) -> bool {
    envelope.check_key(key).is_ok() && verify_inclusion(authority, commitment, key, proof)
}

/// Facts about an operation that [`BunkerPolicy`] looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Operation {
    /// Value moved, in lamports (or the asset's base units).
    pub lamports: u64,
    /// The owner asked for Bunker protection on this operation.
    pub opt_in: bool,
}

/// Which operations carry a PQ envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BunkerPolicy {
    /// Operations moving at least this much are Bunker operations.
    /// `u64::MAX` disables the threshold (opt-in only).
    pub min_lamports: u64,
}

impl Default for BunkerPolicy {
    /// Opt-in only.
    fn default() -> Self {
        Self {
            min_lamports: u64::MAX,
        }
    }
}

impl BunkerPolicy {
    /// True if `op` should carry a Bunker envelope.
    pub fn requires_pq(&self, op: &Operation) -> bool {
        op.opt_in || op.lamports >= self.min_lamports
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::arithmetic_side_effects)]
    use {super::*, crate::PqKeypair};

    const SEED: [u8; 32] = [0x42; 32];
    const MSG: &[u8] = b"bunker test tx message";

    fn signer() -> PqKeypair {
        PqKeypair::derive(&SEED, recommended_scheme().unwrap(), 0).unwrap()
    }

    #[test]
    fn preference_order() {
        let r = recommended_scheme().unwrap();
        if cfg!(feature = "falcon") {
            assert_eq!(r, SchemeId::FN_DSA_512);
        } else if cfg!(feature = "slh-dsa") {
            assert_eq!(r, SchemeId::SLH_DSA_SHA2_128S);
        } else {
            assert_eq!(r, SchemeId::ML_DSA_44);
        }
    }

    #[test]
    fn inline_round_trip_and_verify() {
        let kp = signer();
        let env = BunkerEnvelope::sign_inline(&kp, MSG).unwrap();
        let bytes = env.to_bytes().unwrap();
        assert_eq!(bytes.len(), env.wire_len());
        assert_eq!(
            bytes.len(),
            ENVELOPE_HEADER_LEN + KEY_REF_LEN + env.scheme.signature_len().unwrap()
        );
        let back = BunkerEnvelope::from_bytes(&bytes).unwrap();
        assert_eq!(back, env);
        let key = kp.registry_key();
        back.verify_inline(&key, MSG).unwrap();
        assert!(back.verify_inline(&key, b"other").is_err());
        assert_eq!(
            back.verify_out_of_band(&key, MSG, &[]),
            Err(BunkerError::WrongKind)
        );
    }

    #[test]
    fn key_ref_is_smaller_than_key_and_checked() {
        let kp = signer();
        let env = BunkerEnvelope::sign_inline(&kp, MSG).unwrap();
        let key = kp.registry_key();
        assert!(KEY_REF_LEN <= key.key.len());
        let other = PqKeypair::derive(&SEED, kp.scheme(), 1)
            .unwrap()
            .registry_key();
        assert_eq!(
            env.verify_inline(&other, MSG),
            Err(BunkerError::KeyMismatch)
        );
    }

    #[test]
    fn out_of_band_is_68_bytes_and_binds_signature() {
        let kp = signer();
        let (env, sig) = BunkerEnvelope::sign_out_of_band(&kp, MSG).unwrap();
        let bytes = env.to_bytes().unwrap();
        assert_eq!(bytes.len(), 68);
        let back = BunkerEnvelope::from_bytes(&bytes).unwrap();
        let key = kp.registry_key();
        back.verify_out_of_band(&key, MSG, &sig).unwrap();
        let mut bad = sig.clone();
        bad[0] ^= 1;
        assert_eq!(
            back.verify_out_of_band(&key, MSG, &bad),
            Err(BunkerError::EvidenceMismatch)
        );
        assert_eq!(back.verify_inline(&key, MSG), Err(BunkerError::WrongKind));
    }

    #[test]
    fn registry_inclusion() {
        use clawd_pq_key_registry_interface::commitment::{
            authority_commitment, inclusion_proof, sort_keys,
        };
        let kp = signer();
        let env = BunkerEnvelope::sign_inline(&kp, MSG).unwrap();
        let mut keys: Vec<PqPublicKey> = crate::enabled_schemes()
            .into_iter()
            .map(|s| PqKeypair::derive(&SEED, s, 0).unwrap().registry_key())
            .collect();
        sort_keys(&mut keys);
        let authority = [7u8; 32];
        let commitment = authority_commitment(&authority, &keys).unwrap();
        let idx = keys.iter().position(|k| k.scheme == kp.scheme()).unwrap();
        let proof = inclusion_proof(&keys, idx).unwrap();
        assert!(verify_key_in_registry(
            &env,
            &authority,
            &commitment,
            &keys[idx],
            &proof
        ));
        assert!(!verify_key_in_registry(
            &env,
            &[8u8; 32],
            &commitment,
            &keys[idx],
            &proof
        ));
    }

    #[test]
    fn rejects_malformed() {
        let kp = signer();
        let env = BunkerEnvelope::sign_inline(&kp, MSG).unwrap();
        let bytes = env.to_bytes().unwrap();
        assert_eq!(
            BunkerEnvelope::from_bytes(&bytes[..bytes.len() - 1]),
            Err(BunkerError::Malformed)
        );
        let mut long = bytes.clone();
        long.push(0);
        assert_eq!(
            BunkerEnvelope::from_bytes(&long),
            Err(BunkerError::Malformed)
        );
        let mut v = bytes.clone();
        v[0] = 2;
        assert_eq!(BunkerEnvelope::from_bytes(&v), Err(BunkerError::Version(2)));
        let mut k = bytes.clone();
        k[1] = 9;
        assert_eq!(BunkerEnvelope::from_bytes(&k), Err(BunkerError::Malformed));
        let mut s = bytes;
        s[2] = 0x30;
        s[3] = 0;
        assert_eq!(
            BunkerEnvelope::from_bytes(&s),
            Err(BunkerError::UnknownScheme(0x30))
        );
        assert_eq!(BunkerEnvelope::from_bytes(&[]), Err(BunkerError::Malformed));
        let short = BunkerEnvelope {
            scheme: env.scheme,
            key_ref: env.key_ref,
            evidence: Evidence::Inline(vec![0; 3]),
        };
        assert_eq!(short.to_bytes(), Err(BunkerError::Malformed));
    }

    #[test]
    fn policy() {
        let p = BunkerPolicy::default();
        assert!(!p.requires_pq(&Operation {
            lamports: u64::MAX - 1,
            opt_in: false
        }));
        assert!(p.requires_pq(&Operation {
            lamports: 0,
            opt_in: true
        }));
        let t = BunkerPolicy {
            min_lamports: 1_000,
        };
        assert!(!t.requires_pq(&Operation {
            lamports: 999,
            opt_in: false
        }));
        assert!(t.requires_pq(&Operation {
            lamports: 1_000,
            opt_in: false
        }));
    }

    #[test]
    fn message_is_domain_separated() {
        let m = bunker_message(MSG);
        assert!(m.starts_with(MESSAGE_TAG));
        assert_eq!(m.len(), MESSAGE_TAG.len() + 32);
        assert_ne!(bunker_message(b"a"), bunker_message(b"b"));
    }
}
