# PQ registry: target-specific proof handoff

Status: open research gate. No release authorization or formal attestation.

## Verified baseline
- Source under review: historical deployment revision 331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5.
- Historical raw ELF digest b8630c65d17731e4bb15538622cb9f4341b1db394600738be261fdc92c58518c, 77,896 bytes; exact reproduction in repository CI run 48706219776.
- Model revision 43a1b13b8f9de97f077f2262c78004d18e7552d9: run 48870656577, job 150285916272, 83 audited theorem declarations with allowed axioms, mandatory finite cross-language conformance passed.
- Representation preservation is proved for the abstract model under its stated width and well-formedness hypotheses. It is not an independently derived Rust or executable relation.

## Third-party verifier status
The archived Aristotle run 53cc44c7-7633-49e4-a51f-e3577516e476 is COMPLETE_WITH_ERRORS. The official Solana property list is 0 proved, 0 refuted, 12 unresolved. The provider reports proofs for its Linux host build only; no new target proof artifacts were published in the archived download. The standalone staged workspace is not the historical deployment build. Do not transfer these claims to the deployed program.

## Next target-specific proof work
1. Select a Rust semantics or translation supported for the actual Solana target and bind its source and dependency identity to the historical build. Record unsupported constructs and any semantic assumptions explicitly.
2. Establish the concrete representation relation to the existing abstract model, including account metadata, canonical bytes, and integer/runtime boundaries. Check initial-state relation, successful transition simulation and error semantics independently; do not define the implementation as a call to the specification.
3. Select an sBPF semantics and checker compatible with the historical arch and toolchain. Establish the executable-to-source or executable-to-model relation for the exact historical ELF digest. Do not substitute a newly compiled Lean executable or a host binary.
4. Require machine-checkable proof artifacts and an independent review of both the theorem statements and their assumptions. Compare all reviewed artifacts against the subject identity in the canonical receipt.
5. Only after those gates, review the unsigned attestation format in pq-formal-attestation-review.md and independently confirm live deployment identity. No wallet, signing, transaction or upgrade is requested.

## Reviewer deliverables
- Exact target and toolchain identity, dependency and artifact hashes.
- Proof statements, source translations, proof artifacts and replay instructions.
- Trust/assumption inventory and kernel-check results.
- Per-property results (proved, refuted or unresolved) with scope.
- Reviewer identity, independence declaration, date and signed review report.

Independent review tracking: issue #20. The archived provider report is evidence of an incomplete attempt, not independent approval. A new provider run is not authorized or initiated by this handoff.
