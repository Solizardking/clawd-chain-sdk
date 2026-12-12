# Witness v1 — statement inventory and reviewer handoff

Scope: historical 91-declaration model at ece23f5e7091f4748aca459a566fe55c4236f6f1. The current main branch may contain additional declarations; do not substitute them. The declaration index is copied from the pinned axiom manifest. It is not itself the theorem statement manifest.

The fresh CI workflow checks all tracked formal/vector source hashes by recomputing the original source inventory and comparing its exact SHA-256 with the downloaded archive record. It exports the Lean-rendered types of each audited declaration in order with explicit arguments, full names and universes, repeats the axiom audit and hashes the statement and assumptions artifacts. Rendered types are toolchain-specific display text, not a canonical serialization of kernel expressions. The exact source revision and kernel remain necessary. The workflow uses a downloaded launcher and same-project CI; independent external review remains required.

The assumptions file is a draft scope inventory, not a review report. The candidate must remain unsigned until the new artifact is actually available and checked. Do not populate receipt digests from expected values or from the declaration index alone.

## Reviewer enrollment checklist

- Name the reviewer and obtain their independence/conflict disclosure and agreed scope.
- Have the reviewer independently retrieve pinned source and evidence, check hashes, replay the kernel and review the assumptions; record exact toolchain and findings.
- Obtain their reviewed report and digest, and a public Ed25519 SPKI key plus fingerprint through an independently authenticated channel. Confirm identity and possession using an approved organizational process.
- Record approved repository/scope, validity, revocation contact and trust-registry change approval. The private key must stay under the reviewer's control.
- Review all receipt fields and the signer trust policy before issuance. A signature authenticates the assertion, not execution permission or runtime correctness.

No reviewer, public key, approved trust entry, signature, certificate, production capability or on-chain operation is created by this PR.
