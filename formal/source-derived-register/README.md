# P4.5c.1 — successful reference register effect bridge

Candidate pending CI. Historical Rust pure reference processor at 331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5. The restricted adapter recognizes its reviewed register branch and lowers the successful record/deposit effect into a mathematical pair. A conditional Lean theorem compares application of that effect to stepRegister under explicit system-program, empty-record, writable, scheme-validation and sufficient-funds premises.

Trusted boundaries: source recognition, lowering, width representation, Rust saturating subtraction interpretation, pack validation, and the mapping of the Rust effect into the abstract model. The theorem starts after top-level dispatch, and only addresses successful register effects. It neither proves that actual Rust executions establish these premises nor proves error ordering, PDA derivation, runtime account ownership, CPI, overflow checks, or sBPF behavior. Negative controls reject unrecognized source syntax and an intentionally changed generated mathematical effect. No production implementation changes or authority changes.

P4.5b.2 passed corrected workflow 49619676907, job 152811235113; artifact 16917444005 reported SHA-256 50ee7a10d88aededba288bf206cae4d9fa848a5738a4ba1476a0a9ce0aed9a4c. Existing 94-declaration Witness remains separate.
