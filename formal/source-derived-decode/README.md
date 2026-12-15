# P4.5b.2 — source-derived record decoder projection

Candidate, pending CI. Subject: historical state.rs and lib.rs at 331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5.

The adapter recognizes the exact reviewed unpack body and record layout, then emits a separate mathematical decoder with an Option projection (the recognized invalid-data result is represented by none). The kernel checks equality for every model byte list and an arithmetic obligation for dynamic scheme-field ranges, under the count and index bounds. The workflow rejects unsupported syntax and requires a synthetic changed version to fail the equality proof. Axiom checking is explicit.

Trust boundary: source recognition and lowering, shared scheme-list validation, little-endian primitives, slice/array interpretation, error projection and Rust evaluation behavior are trusted assumptions. The range theorem concerns Nat arithmetic, not actual Rust indexing or runtime memory safety. No full Rust decoder semantics, panic freedom, executable correspondence, or independent certification is claimed. The historical model's executable definitions are pinned; these new statements are separate from Witness 94.

P4.5b.1: merged SDK #47 at 775d5bb476f0049dea2ed01bcbf93866fe897ca9; dedicated job 152808310988 (run 49618873593) succeeded, including axiom-free packImage_agrees, unsupported syntax rejection and version negative control. Artifact 16916747511, reported SHA-256 2542601ec1d4f6031f2734afd128e5662adf7a1ec84e65f5e42748acd2ddd373.

No production code or authorization changes.
