# P4.5c.2 — successful reference replace effect bridge

Candidate pending CI. Recognizes the reviewed replace branch of the historical Rust pure reference processor at 331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5. Its mathematical effect projection changes the commitment, schemes and updated slot, and preserves the authority, deposit and registration slot. Two candidate Lean theorems establish conditional agreement with stepReplace and mathematical field preservation.

Explicit premises: existing record, matching authority, successful scheme validation. Trusted assumptions: exact source recognition, Rust clone/field-update lowering, pack validation, data-width interpretation and mathematical effect mapping. No full Rust operational semantics, error-path proof, account runtime or sBPF refinement is claimed. Negative controls reject altered source syntax and a changed generated timestamp effect.

P4.5c.1 passed job 152816952690, run 49621280634; artifact 16918283723, reported SHA-256 58469150243983f750d8a4fbf7deb9547f98f145aeac8522988b4e312c3d005e. Register effect theorem uses propext only; negative control rejected. New statements remain separate from Witness 94. No production changes or authorization.
