# Independent review — Witness 94-declaration packet

Status: unsigned, awaiting independent reviewer. Model-only scope. The separate 91-declaration packet remains unchanged.

Subject: Solizardking/clawd-chain-sdk, source 7efb62a792f4429568ace34473f91f106f6bf667, Lean 4.36.0 (611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9).
Artifact: https://github.com/Solizardking/clawd-chain-sdk/actions/runs/49439646624/artifacts/16832612969
Archive SHA-256: a849c8016714827e1082b687c85a5f26e35c918759b9b8b91941d84296a76888
Evidence readback: docs/evidence/witness-94-archive-readback.json
Unsigned packet: docs/evidence/witness-94-review-packet.json

## Reviewer deliverables
- Disclose reviewer identity, independence, conflicts, environment, scope and review date.
- Independently retrieve exact artifact and pinned source. Recompute ZIP hash, nine member checksums and actual tracked source inventory, checking all paths and hashes against pinned source. The maintainer-side readback verified archive consistency, not actual source files independently.
- Independently replay Lean build and complete 94-declaration axiom audit. Compare the 94 ordered statement types, including the three semantic bridge statements. Review permitted axioms and all unproved assumptions. Rendered types are not canonical kernel expressions.
- Record commands, toolchain and output hashes, findings and a scoped approve/reject decision in a final report. Compute the report digest outside the report itself.
- Independently authenticate reviewer identity and public Ed25519 SPKI fingerprint. Obtain separate owner approval of reviewer key, scope, validity and revocation policy. Existing trust registry remains empty and inactive.
- Only the authorized independent reviewer may complete and sign a reviewed receipt after approval. The current draft intentionally fails receipt validation. No private key requested.

Review scope: LEAN_MODEL_AUDIT_ONLY. Neither universal Rust correspondence nor full sBPF semantic refinement is supplied by the semantic bridge or this packet. Do not issue a runtime certificate, native PQ authorization, executable correctness certificate or on-chain attestation from this evidence. Track remaining gates in issue #20. No signing, transactions, deployment or wallet action.
