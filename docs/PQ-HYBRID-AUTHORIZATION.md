# Hybrid PQ authorization — research specification (v0.1)

Status: proposed, non-deployed. The registry remains unchanged. The existing Anchor example is enrollment-gated, not a PQ signature authorization gate. No assets should rely on this design until implementation, independent review and test-only rehearsal are complete.

## Scope

A future separate gate must require both classical owner consent and cryptographic PQ authorization for the same canonical operation. Registry enrollment and key inclusion are necessary discovery checks, not possession or signature checks. The current Anchor helper pins the Clawd Chain registry ID; Solana devnet/mainnet need separately validated cluster configuration.

## Policy contract

- Canonical versioned authorization binds deployment/network identity, gate program, vault, owner, action, asset, amount, recipient, policy epoch, registry commitment, nonce and expiry. Reject unsupported versions/schemes and ambiguous encodings.
- Validate current registry record ownership, canonical address, authority, scheme and concrete key inclusion. Freeze or explicitly govern enrollment/rotation/recovery so classical authorization alone cannot silently replace the PQ factor protecting assets.
- Require owner consent and successful verification of the identical canonical action by an approved pinned PQ verifier. Verifier identity, input encoding, result semantics, executable provenance and upgrade policy are prerequisites, not assumptions to hide.
- Require a per-vault current nonce, bounded expiry, checked arithmetic and an atomic nonce consumption and authorized state transition. No nonce reset, wraparound or partial transfer on failure. Any staged data must be bound to the same action and consumed only once.
- No arbitrary verifier selection, bypass fallback or cached enrollment event as authorization. Unknown or unavailable dependencies fail closed.
- Transaction-size and compute feasibility remain to be measured using test-only keys and synthetic funds. No mainnet signing, deployment, migration or funding in this milestone.

## Proof boundary

`formal/PqRegistry/HybridPolicy.lean` models conjunctive acceptance and conditional replay exclusion over mathematical nonces. Evidence fields are abstract propositions, not proved cryptographic facts. The model does not prove message serialization, verifier correctness, runtime correspondence, persistent storage, actual transfer conservation, recovery or finite-width arithmetic. The existing 67-theorem registry audit is separate from the new policy declarations until CI checks them.

## Release gates

1. Kernel check all new declarations and audit their axioms; retain registry conformance.
2. Define versioned canonical message and cross-language vectors; review rotation, recovery and downgrade resistance.
3. Pin verifier artifacts and independently validate their provenance, wire contracts and trust assumptions.
4. Implement a separate test-only authorization gate; verify its concrete checks refine the model, including state persistence, atomicity and finite-width nonce handling.
5. Test both-factor enforcement, message binding, expiry, replay rejection, verifier failure, registry lifecycle and transaction limits in LiteSVM using synthetic fixtures.
6. Independent review, then explicitly approved devnet rehearsal with disposable keys and test assets. Wallet integrations (ZEUS, HADES and Clawd Wallet) must not advertise PQ custody until these gates pass.

Evidence baseline: https://github.com/Solizardking/clawd-chain-sdk/actions/runs/48706219776 (registry byte reproduction and model audit; not a proof of this new gate). Falcon/FN-DSA research: https://github.com/aeyakovenko/lean-svm/pull/37. External OtterSec verification remains a separate milestone.
