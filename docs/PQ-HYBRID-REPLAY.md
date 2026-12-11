# Pinned hybrid model replay

Replay subject: SDK merge ece23f5e7091f4748aca459a566fe55c4236f6f1, Lean 4.36.0 kernel commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9. Expected audit count 91. Prior passing CI: 48890141539.

The fresh runner checks the exact source, hashes tracked proof and vector inputs, rebuilds, runs conformance and audits each theorem against the existing axiom allowlist. It records logs and SHA-256 inventory. This is a repeatable same-repository CI replay, not independent third-party review. The launcher download remains a supply-chain assumption. Hash manifests are unsigned and do not authenticate their origin.

For an authenticated receipt, an independent reviewer must retrieve the exact sources and evidence via trusted channels, independently replay and compare the hashes, record the exact statement scope and assumptions, and sign a reviewed canonical evidence record with a separately managed authorized signing identity. Verification must establish signer trust and artifact identity; a digest or CI pass alone is not a signature. No signing key provisioning, signatures, certificates or deployment are included here.

Concrete implementation correspondence, actual runtime atomicity, validator transport, wallet integration, independent security review and approved test-only devnet rehearsal are not completed by replay.
