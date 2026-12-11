# Hybrid authorization: model correspondence and release boundary

Status: offline abstract research. The new declarations passed CI kernel checking and axiom audit in run 48890141539, job 150354225543. Not an executable authorization gate or a Rust-to-Lean proof.

## Existing evidence

- FN-DSA reference, Lean fast/spec and compiled verifier agreed on 23 synthetic fixtures: workflow 48872356811.
- Rust transaction v1 serialization workflow 48879094723 measured 2,129 bytes for an unsigned envelope with 1,951 inert bytes. No validator execution, no valid signature and no complete authorization transaction.
- The completed Lean job audited 91 declarations (75 prior policy/registry declarations, eight representation declarations and eight new hybrid model declarations); allowed axioms only. The complete workflow was still running when this job was inspected.

## New model

HybridAtomicModel.lean introduces abstract boolean observations and proves the correspondence between their conjunction and the existing HybridAccepted proposition, then specifies an abstract event transition with a bounded mathematical nonce and mathematical commit counter. The intended theorems establish successful transition refinement, unchanged state on rejection, nonce upper bound, exhaustion rejection, immediate replay exclusion and visible commit. The event counter is not an asset balance. Observations are assumptions, not trusted runtime booleans.

## Open correspondence obligations

Concrete evidence must eventually justify each observation independently. The runtime representation, canonical serialization, cryptographic evidence, actual validator acceptance, persistent storage, failure rollback, concurrency, lifecycle/recovery and asset conservation require separate proofs and reviewed implementation. No wallet or program may authorize an action based on this model or a caller-supplied boolean.

## Integration gates

ZEUS and Clawd Wallet: review consent UX and wallet compatibility before implementing test-only signing. HADES: distinguish a CI result from a deployment attestation and verify evidence provenance before displaying a receipt. AXIOM: identify exact theorem statements, source/toolchain and permitted axioms; never infer a runtime certificate from these abstract results. Independent review must cover these boundaries and unresolved runtime correspondence before any explicitly approved devnet rehearsal with disposable keys and test funds.

No production authorization, wallet migration, signing, chain transactions or deployment in this change.
