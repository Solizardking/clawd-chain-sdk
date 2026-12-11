# CLAWD LEAN Witness v1 — research receipt standard

Status: experimental, offline reference verification. Not a deployed certificate authority, proof service, wallet authorization or on-chain attestation.

## Signed scope and representation

The only supported scope is LEAN_MODEL_AUDIT_ONLY. A valid signature authenticates the named signer's assertion, not mathematical correctness, archive availability, independent review, runtime correspondence, custody or authorization. The consumer must independently retrieve and hash the identified files, replay the proofs, review assumptions and validate the reviewer report.

The canonical field order is defined by research/lean-witness/witness.mjs: schema, scope, repository, sourceCommit, kernelVersion, kernelCommit, theoremManifestSha256, sourceInventorySha256, evidenceInventorySha256, archiveSha256, assumptionsSha256, workflowRun, artifactId, declarations, unauthorizedAxioms, reviewReportSha256, signerId, issuedAt, expiresAt. All fields are required, unknown fields rejected. SHA-256 digests are lowercase 64-character hex; source/kernel Git IDs are lowercase 40-character hex. Times are UTC seconds in YYYY-MM-DDTHH:MM:SSZ; integers are positive JavaScript safe integers except unauthorizedAxioms which must equal zero. Canonical bytes are UTF-8 JSON of the fixed ordered array of validated ASCII scalar values, without whitespace. Ed25519 signs ASCII CLAWD-LEAN-WITNESS-V1 followed by one NUL byte and canonical bytes. Envelope holds receipt and 128-character lowercase hex signature. Receipt identifier is SHA-256 of canonical bytes (not a signature). Parse with duplicate-name rejection at any untrusted wire boundary; the reference accepts already-parsed objects only and is not a network parser.

The exact theorem manifest, source hash inventory, evidence hash inventory, archive, assumptions inventory and reviewer report are separate byte artifacts. Hash the actual bytes without normalization. The manifest must identify theorem names and statements; the assumptions inventory must enumerate permitted axioms and unproved claims. No placeholder hashes are accepted for real issuance; the verifier checks shape and authentication, not contents.

## Trust policy

Use a locally configured reviewed signer registry, scoped by repository and receipt type, with an Ed25519 public-key SPKI SHA-256 pin, validity interval and enabled status. Never accept public keys supplied by a receipt. Registry enrollment, revocation, identity verification, rotation and distribution require independently reviewed operational policy. No trusted production signers are configured here. The caller supplies trusted current time; production clock and registry management are not implemented.

## Consumer contract

AXIOM: replay exact statements and inventory, independently verify provenance, and display scope and missing obligations. HADES: display signature authentication separately from evidence validation and link to artifacts. ZEUS and Clawd Wallet: informational only; never authorize signing, assets or custody from this record. All verification outcomes have executionAuthorized=false and runtimeCertificate=false. Public integrations are not part of this PR.

## Initial evidence

See docs/evidence/lean-witness-v1-candidate.json. GitHub reports the replay archive SHA-256; not independently downloaded and hashed in this change. The required manifest and review digests are absent, so this candidate is explicitly unsigned and is not a conforming witness receipt. No reviewer has been appointed. Synthetic tests use disposable keys and fabricated hashes only.

Run node --test research/lean-witness/witness.test.mjs. No network, wallet, or persistent keys are used by the tests.
