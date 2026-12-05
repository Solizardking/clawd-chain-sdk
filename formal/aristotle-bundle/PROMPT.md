Verify the Solana program in clawd-pq-key-registry-program (entrypoint
`process_instruction` -> `processor::process`, target_os = "solana") together
with the parts of clawd-pq-key-registry-interface it calls, against the
properties P1-P12 in SPEC.md. State each property's verdict separately.

Treat as assumptions (contracts), not facts to prove: the Rent and Clock
sysvars (Clock::slot is non-decreasing), the system program's create_account /
transfer / allocate / assign semantics, that a PDA is never an Ed25519 signer,
and that only the owning program can debit or write its accounts.

Out of scope: the system program itself, commitment.rs Merkle/inclusion code
(never called by the program), compute units, and the deployed binary.

reference-lean-model/ is a hand-written Lean 4 model of the same properties
(see docs/FORMAL-VERIFICATION.md for the mapping); use it only as a guide to
intent. The program stores commitments only and does not verify post-quantum
signatures; do not attempt to prove that it does.
