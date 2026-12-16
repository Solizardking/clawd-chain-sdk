# HADES / AXIOM — scoped hybrid research evidence handoff

This contract is for read-only research display, not an authorization, signature, formal runtime certificate or on-chain attestation. The companion JSON is a transcription of CI observations and contains no secret or signed transaction.

## Consumer responsibilities

HADES: display individual test outcomes with source revision, exact artifact identity, workflow and scope. Label the model audit separately from the compiled verifier and inert serializer. Link to original evidence. Do not render a verified deployment or signed receipt badge for this unsigned record.

AXIOM: independently obtain the pinned source and toolchain, replay kernel checks, compare statements and allowed axioms, and record evidence digests before issuing any scoped proof certificate. A proof certificate must identify the exact proved statements and assumptions. No claim about actual runtime behavior is implied by a passing model audit.

ZEUS and Clawd Wallet: the evidence is informational only. Do not use these statuses to enable signing, custody, withdrawal, recovery or policy changes. The Rust v1 test does not establish browser or wallet transport support.

## Concrete correspondence obligations

A future independently reviewed proof must relate actual implementation state and its decoded representation to the model, including successful and unsuccessful transitions, external verifier and registry assumptions, persistence, concurrency, rollback and lifecycle. Runtime atomicity must be established separately from the abstract event transition. The model commit count is not a balance. No implementation of an authorization engine is included here.

## Release gate

Independent review and explicitly approved test-only devnet rehearsal remain separate milestones. No reviewer has been appointed; no runtime certificate has been issued; no chain transaction, deployment or integration has been performed.

Evidence links:
- https://github.com/Solizardking/clawd-chain-sdk/actions/runs/48890141539/artifacts/16576406716 (completed Lean job; other jobs in that run were still running at observation).
- https://github.com/Solizardking/clawd-chain-sdk/actions/runs/48872356811/artifacts/16569010932
- https://github.com/Solizardking/clawd-chain-sdk/actions/runs/48879094723

This record is intentionally unsigned. Consumer integrations, independent artifact retrieval/replay, signed proof receipts and on-chain attestations are not included.

## Bunker Mode SDK preflight

Run `node scripts/clawd/bunker_evidence_preflight.mjs` from the SDK root (Node.js 22+). Run the same command with `--self-test` for the local regression suite. No dependencies or network are required. It reads the two checked-in research records, compares their verifier revision, ELF digest, run/artifact references, vector count and payload size, then emits a research-only summary. It fails if records claim deployment, release, independent verification or authorization. It does not fetch artifacts, verify signatures, or authenticate evidence. Do not connect this summary to a wallet capability flag.

Keep the public Bunkr demo, the offline mobile PQ lab and actual vault authorization separate. The next SDK milestone is an isolated FN-DSA-only devnet rehearsal with a pinned verifier and disposable test funds, after independent review. Require a vault-bound successful authorization and a receipt for unchanged state when stale, mismatched or missing authorization is denied. Record exact executable digests, cluster, and state readback before making a runtime claim. No release gate is advanced by this preflight.
