# Offline transaction v1 compatibility — research

Status: test proposed; CI required. No actual authorization message, valid signature, key generation, RPC or network submission. This deliberately uses 1,951 zero bytes as an inert size surrogate, not the FN-DSA wire data.

## Inspected SDK surface

- transaction/Cargo.toml: solana-transaction 6.0.0; wincode and verify features.
- message/src/versions/v1/message.rs: v1 typed configuration and message validation.
- transaction/src/versioned/mod.rs: versioned serialization, v1 signature slots, structural and signature checks.
- svm-transaction/src/svm_message/sanitized_versioned_transaction.rs: SVM static interface recognizes v1; this is not validator execution evidence.
- sdk-wasm-js/src/transaction.rs: wraps legacy Transaction, rejects input larger than PACKET_DATA_SIZE (1232). No v1 wallet compatibility claim.
- message/src/versions/v1/mod.rs: historical 4096 protocol limit explicitly not enforced by message crate. Validator policy must be independently checked.

## Measured versus expected

The test expects a 2,129-byte unsigned envelope for one synthetic instruction, two addresses, one default signature slot, and a compute limit config. This is a test hypothesis derived from source wire sizes, not a measurement until CI passes. It checks SDK serialization/deserialization, version, payload preservation, truncation rejection, structural sanitization and rejection of default signatures. No binary transaction is uploaded; only logs. This envelope is not a complete hybrid authorization transaction and cannot be used as one.

## Remaining gates

Runtime/bank support must be confirmed using a separate isolated inert fixture, including size and feature policy. Wallet and RPC compatibility remain unverified. Existing LiteSVM FN-DSA conformance was not a v1 network transport test. No production wallet changes or deployment are authorized.

See PQ-HYBRID-ENGINE-GATES.md and the successful FN-DSA conformance workflow 48872356811 for the independent verifier baseline.
