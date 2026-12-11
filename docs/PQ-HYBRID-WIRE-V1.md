# Canonical hybrid authorization v1 — offline research draft

Status: experimental; not a signing API, verifier adapter, or deployed protocol. One native-lamport withdrawal operation only. No mainnet or devnet execution in this change.

The message is exactly 371 bytes. All integers are unsigned little-endian. Concatenation is in the order below; no optional fields, implicit padding, text encoding of addresses, or trailing bytes. Identifiers are 32 raw bytes, not Base58 text. Native lamports are implicit in operation 1; SPL tokens and every other operation are unsupported.

| Offset | Size | Field |
|---:|---:|---|
| 0 | 16 | ASCII CLAWD-PQ-AUTH-V1 |
| 16 | 2 | Registry scheme (only 1: FN-DSA-512) |
| 18 | 1 | Operation (only 1: native withdrawal) |
| 19 | 32 | Network genesis hash |
| 51 | 32 | Gate program |
| 83 | 32 | Vault |
| 115 | 32 | Owner |
| 147 | 32 | Recipient |
| 179 | 32 | Registry commitment |
| 211 | 32 | Enrolled public-key digest (SHA-256 of exact canonical public-key bytes) |
| 243 | 32 | Approved verifier program |
| 275 | 32 | Approved verifier executable digest |
| 307 | 32 | Vault incarnation identifier |
| 339 | 8 | Amount in lamports |
| 347 | 8 | Policy epoch |
| 355 | 8 | Nonce |
| 363 | 8 | Expiry slot |

Offline codecs reject invalid length/domain/scheme/operation, zero amount, and the maximum u64 nonce (reserved to prevent successor overflow). Other values are syntactically encoded, not accepted as authorization. A runtime must independently derive and compare all context fields, enforce policy epoch, registry ownership/address/current commitment and key inclusion, pin verifier identity and executable/upgrade policy, authenticate both factors over the same operation, check current nonce, expiry and balances, and persist the state transition atomically. Vault incarnation must never be reused for a reset nonce; creation/recovery/rotation need a separate reviewed design. No client-supplied digest or boolean is a cryptographic proof.

The signature profile is deliberately not finalized: the exact FN-DSA context, message preprocessing, verifier input/result contract, and provenance must be independently reviewed before signing or integration. No Falcon encoding equivalence is assumed merely because the registry scheme ID is shared. The upstream Lean SVM PR #37 was open at review; no verified deployment is asserted.

## Reproduce offline

From the repository root: `python3 scripts/clawd/hybrid_wire_v1.py` and `rustc --edition=2021 --test research/hybrid-wire/wire.rs -o /tmp/clawd-hybrid-wire-test && /tmp/clawd-hybrid-wire-test`. Both use the same synthetic golden fixture and rejection cases. They test serialization only, not signature correctness, authorization, transfer semantics, or Lean/Rust correspondence.

Evidence baseline: https://github.com/Solizardking/clawd-chain-sdk/actions/runs/48868059651 (75 theorem declarations; separate abstract policy and registry audit).
