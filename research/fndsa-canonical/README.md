# FN-DSA canonical conformance — test-only

Pinned upstream: Solizardking/lean-svm at f55fdf8459abdfc9fa30a6e44dd2fc4aeae5582c (aeyakovenko/lean-svm PR #37, open at review). Uses the locked upstream fn-dsa 0.4.0 dependency, raw-message mode and the proposed 16-byte ASCII context CLAWD-PQ-AUTH-V1. This is an experiment, not a finalized signing profile.

The test fixture uses the merged 371-byte wire layout and substitutes the actual disposable public-key digest at offset 211. All other identifiers are synthetic. The generated vectors contain only public keys, signatures and synthetic messages; no private key is published. Reference expectations are explicit and checked before passing vectors to both pure Lean verifier variants and the compiled verifier in local LiteSVM. CI records the candidate binary hash and logs, not an attestation of a deployed program.

Expected direct instruction payload: 897 + 666 + 1 + 16 + 371 = 1951 bytes, exceeding the legacy 1232-byte transaction limit before overhead. LiteSVM acceptance alone is not evidence of network transport feasibility. A separately reviewed account/CPI transport design and runtime policy enforcement remain required.

The tests do not establish production key enrollment soundness, cryptographic security of all allowed keys, formal compiler-to-runtime correspondence, verified deployment, or atomic custody authorization. Upstream test coverage is not a substitute for independent review of key generation and enrollment. No devnet or mainnet operations, no signing of real transactions, no wallet migration. CI has to run before any pass claim.
