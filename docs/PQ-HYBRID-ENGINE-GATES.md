# Hybrid Authorization Engine — transport study and release gates

Status: offline research only. No new signing API, executable gate, asset operation, registry upgrade, deployment or network rehearsal. The verifier conformance gate is satisfied for the specific test evidence below; the authorization engine is not verified.

## Evidence baseline

See [machine-readable verifier evidence](evidence/fndsa-canonical-conformance.json), transcribed from successful CI run 48872356811. The pinned candidate ELF is 10,872 bytes, SHA-256 8f1ed507b61d8862ef663387679813de9913bc1cf8d9dcf2a52db9e225ea6ad1. All 23 synthetic vectors passed (one valid, 22 invalid; no random fuzz cases in this run). Compiler lowering, optimization and refinement checks passed. Separately, 75 registry/policy declarations passed their axiom audit. These are scoped claims, not a universal theorem of signature security or wallet correctness.

## 1. Transport feasibility

Keep the existing 371-byte canonical message unchanged. The candidate verifier's complete payload is 1,951 bytes. Solana Foundation documentation as reviewed 2026-12-11 describes legacy/v0 limits of 1,232 bytes and a v1 limit of 4,096 bytes. The proposed 8,192-byte v1 limit (SIMD-0742) is not scheduled; do not depend on it.

| Format | Documented total ceiling | Payload-only remainder | Classification |
|---|---:|---:|---|
| Legacy/v0 | 1,232 | -719 | Impossible for direct payload |
| v1 | 4,096 | 2,145 | Candidate, not measured end-to-end |
| Proposed future v1 | 8,192 | 6,241 | Out of scope |

Remainder excludes all transaction overhead. A positive value is not a transport acceptance result. Evaluate the simplest supported v1 path first: require target cluster/bank capability and serializer, wallet, RPC and runtime compatibility, actual complete serialized size, resource limits and local synthetic execution evidence. Consider account-backed transport only if necessary, subject to a separate review of integrity, lifecycle, atomicity and resource limits. Never fall back to weaker authorization. This study intentionally does not implement either path.

Sources: https://solana.com/developers/docs/core/transactions/transaction-structure and https://solana.com/upgrades/doubling-transaction-sizes.

## 2–9. Acceptance gates

| Milestone | Evidence needed before completion |
|---|---|
| Implementation correspondence | Versioned model, implementation revision, kernel-checked correspondence claims and explicit assumptions for serialization, cryptography, storage and runtime semantics. |
| Atomic authorization and nonce consumption | Independently reviewed state-transition model and evidence of both-factor enforcement, rollback, nonce uniqueness, finite-width safety and lifecycle/recovery invariants. |
| ZEUS | Reviewed test-only wallet interface; clear consent, no production signing or custody claims. |
| HADES | Read-only evidence display with immutable candidate artifact identity, source revision, check scope, outcome and distinction between CI evidence and on-chain attestation. |
| AXIOM | Kernel-checked statement and proof identities, toolchain, axiom report, exact scope and unproved obligations; no certificate claim without verification. |
| Clawd Wallet | Non-custodial test-only UX and explicit reviewed integration with hardware/wallet support and failure semantics. |
| Independent security review | Reviewer external to the implementation team, recorded scope and findings, closure of blocking issues, reviewed artifact pins and release decision. |
| Devnet rehearsal | Explicit approval after review; isolated test program, disposable test keys and test funds, documented reproduction and rollback/stop criteria; no mainnet transactions. |

All production capabilities remain disabled pending the relevant gates. Product evidence consumers must not interpret a passing verifier test or a registry enrollment event as an authorization receipt. No integration or deployment is performed by this study.
