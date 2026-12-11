# PQ registry refinement and independent review

## Established evidence

- Historical deployment source: 331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5.
- CI run 48706219776 reported a 77,896-byte exact reproduction of the historical deployed program and a 67-theorem Lean model audit.
- The local model archive digest is operator-reported; the archive has not been inspected by this workflow.
- These are distinct from universal correspondence, independent review and on-chain proof publication.

## Correspondence work

The new correspondence CI checks that executable model definitions and vectors match the historical checkout, installs a pinned Lean toolchain, checks the reviewed model and compares historical Rust with the model using the existing conformance test. The test is finite evidence only.

For a universal correspondence proof, define the Rust semantics and a representation relation between concrete account/state transitions and the Lean model. State all assumptions about account representation, integer widths, sysvars, PDA derivation and external program effects. Establish initialization, successful transition preservation, error behavior and the frame relation, with independently kernel-checked statements. Document properties that are outside the relation. Do not introduce trusted axioms to stand in for correspondence.

For executable refinement, bind the proof to the historical ELF and precise sBPF semantics, including loader and runtime assumptions. Establish the relation between compiled execution and the specification; deterministic compilation and finite vector agreement do not establish it. Do not claim this stage is complete before an independent proof check.

## Independent review

An independent reviewer should reproduce the pinned source and artifact in a separate clean environment, check exact subject identity and the axiom manifest, and review the correspondence statements, assumptions and scope. Record reviewer identity, independence declaration, dates, toolchain identity, checks performed, evidence digests, scope and limitations. A repository CI runner is not an independent reviewer.

## AXIOM and HADES

Consume docs/evidence/pq-registry-assurance.json as a scoped evidence record. Retain evidence origin and status per item. Show historical byte reproduction, model proof, conformance testing, implementation correspondence, executable refinement and independent review separately. Treat unknown or missing claims as unverified. Do not translate a test or model theorem into a full executable correctness claim. Never import credentials, local paths, or raw private logs. Actual downstream import requires a reviewed adapter and consumer-side validation.

## On-chain attestation

A future reviewed receipt must bind network, program ID, ProgramData address, deployment slot, exact artifact hash, source revision, proof statement identity, assumptions, evidence digests and reviewer identity. A build attestation is not a formal proof attestation. Independently read back the current deployed identity before preparing any attestation; invalidate stale claims after upgrades. No signing, transaction submission, deployment, authority changes or release authorization in this work.
