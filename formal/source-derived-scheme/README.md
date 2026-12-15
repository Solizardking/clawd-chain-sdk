# P4.5a — restricted source-derived scheme correspondence

Status: proposed, CI required.

The historical Rust source at 331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5 defines two pure metadata functions, public_key_len and is_registrable. This adapter extracts numeric constants and a limited match grammar from that exact file, emits independent Lean definitions and checks two universally quantified equalities over UInt16 against the existing Lean model. It does not use the model as its implementation. The workflow checks the kernel axiom inventory, rejects unsupported match syntax and requires a changed source constant to fail the equality proof.

Trust boundary: the Python extractor and the interpretation of Rust syntax, pattern matching, Option and integer representation are trusted, not formally verified. This is not a general Rust compiler or a verified Rust frontend. Source pinning and the previous exhaustive compiled-host comparison corroborate, but do not prove, the translation. No universal registry correspondence, runtime correctness, cryptographic security, independent review, or executable refinement is claimed. The two statements are separate from the existing 94-declaration Witness inventory.

P4.4 baseline: CI 49617587126, artifact 16917301000, 60 successful synthetic lifecycles / 180 transitions. No deployment or signing.
