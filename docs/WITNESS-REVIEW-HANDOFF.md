# Witness v1 — single-artifact reviewer handoff

The review packet selects only the newer statement inventory ZIP (artifact 16627176332) for every archive and inventory field. The earlier replay ZIP remains historical corroboration, not a source of interchangeable receipt digests. The draft is intentionally invalid for signing: reviewer report digest, signer identity, issuance and expiration are null. Do not sign or attempt to pass this draft to the verifier.

Review order:
1. Independently retrieve the statement artifact and exact source; verify the bytes and replay the pinned proofs.
2. Complete the review report template, including limitations and decision. Resolve blocking findings.
3. Independently authenticate the reviewer and their public key; obtain explicit trust registry approval. The registry draft starts empty and is not runtime configuration.
4. Review the completed receipt fields against the final report and verified artifact. Only the authorized reviewer may sign with their own key.
5. Verify the final receipt using an independently approved trust configuration; preserve the distinction between signature validity and independently validated evidence.

No reviewer has been appointed; no independent report is returned; no public key is approved. This packet is for handoff only. The existing historical candidate is retained for provenance and is not superseded by a signed receipt. No runtime, wallet, or on-chain actions are included.
