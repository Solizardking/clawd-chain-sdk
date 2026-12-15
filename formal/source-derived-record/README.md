# P4.5b.1 — source-derived successful record image

Candidate, pending CI. Historical Rust state.rs and lib.rs are pinned to 331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5.

The trusted adapter recognizes the reviewed pack body, field widths and key-count bound; translates the successful serialized image into a Lean concatenation; extracts discriminator and version from source; and compares that mathematical image with PqRegistry.encode by kernel definitional equality. The workflow checks the axiom report, rejects unsupported syntax and requires a synthetic changed version to fail the equality.

The equation concerns mathematical byte images, not an operational semantics of Rust. Its interpretation as the successful Rust pack result assumes correct slice-copy/loop lowering, validated scheme lists, 32-byte fields, width bounds and shared little-endian primitive semantics. The adapter's recognition and lowering are trusted. It does not prove Rust validation, panic freedom, unpack, actual account memory or full registry correspondence. P4.2 finite host agreement corroborates the layout but does not discharge those assumptions.

P4.5a CI 49618414100 checked two separate source-derived scheme equalities without axioms and rejected the negative control. Artifact 16915574213, reported SHA-256 c088816f4df3a4d22a06438604dc8f56dda11c3dae7a27c7cbdca8b783128f3b. These statements and this candidate are separate from Witness 94.

No production changes or authorization.
