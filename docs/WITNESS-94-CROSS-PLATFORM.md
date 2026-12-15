# Witness 94 — macOS and Linux evidence comparison

The operator-supplied macOS replay tarball was read directly, and its SHA-256 matched the operator-reported digest. The pinned Linux CI ZIP was also hashed and matched the existing Witness packet. All nine Mac member checksums passed. The 94 ordered unique statement blocks, source inventory (22 entries), assumptions inventory, declaration index, audit summary and axiom log match the Linux artifact byte-for-byte. The 94 logged dependency sets contain only propext, Classical.choice and Quot.sound. The Mac build log reports 45 successful jobs.

Machine-readable receipt: [witness-94-cross-platform-readback.json](evidence/witness-94-cross-platform-readback.json).

The Mac archive is corroborating operator evidence, not independent approval, authenticated hardware provenance, or a replacement for Linux artifact 16832612969 in the unsigned review packet. The archive readback did not run Lean locally or independently obtain all source bytes. Two AppleDouble metadata entries were ignored for evidence comparisons; neither raw logs nor metadata are added to the public repository.

Keep the review packet and signer fields unchanged. AXIOM and HADES may present the scoped cross-platform evidence result, but must preserve independent approval, universal Rust correspondence, full sBPF semantic refinement and on-chain attestation as pending. No runtime authorization, signing, program upgrade or transaction is requested.

Independent review: https://github.com/Solizardking/clawd-chain-sdk/issues/20
