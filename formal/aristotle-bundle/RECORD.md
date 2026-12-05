# Aristotle run record: clawd-pq-key-registry

## Run

| field | value |
|---|---|
| final status | **COMPLETE_WITH_ERRORS ("Review Suggested")**; finished 2026-12-05 01:01 EST. Failure reason: `review_suggested`, "Aristotle finished, but the results might not match what was asked" |
| project id / run id | `d205b09c-7f89-4985-bea6-4e8cf64fa0ee` / `53cc44c7-7633-49e4-a51f-e3577516e476` |
| started | 2026-12-04 19:32:45 EST, via MCP, billed to org `cheshire` after dev confirmed billing |
| owner approval for upload | 2026-12-04 19:30 EST: "Yes, upload the PQ registry bundle to Harmonic Aristotle and start the run" |
| upload id | `92a3a12a-c007-481d-89ff-f8a0b82535d0` (27 files, 122.9 KB unpacked, 0 left out) |
| bundle | `clawd-pq-registry-aristotle.tar.gz`, sha256 `2073cefca1f2810e710010258dba17ba563f96e05ff9370c3e046338dc091579`, 27 files, 35.2 KB; secret scan clean; dry run `Dry run: would upload 27 files (35.2 KB).` |
| prompt | PROMPT.md (verbatim) |
| credits used | **13,190,234 microcredits (1,319 credits)** |
| balance | 48,559,226 before upload (2026-12-04 19:30 EST); 48,472,000 at run start; **27,503,008 after (2026-12-05 01:06 EST)**. The drop (20.97M) exceeds this run's 13.19M because another project on the same org (`dark-protocol-p4-deposit-binding`) was running at the same time. |
| results | `formal/aristotle-results/` (get_run.json, list_properties.json, download/; archive sha256 `d00c2a31861c4a95a4cf28129c4fee1aca69a097d5faa8315c5368c6666dc371`) |
| publish state | Aristotle published nothing (no edited sources, no public Lean specs). Nothing published by us. |

## Official result table

| proved | refuted | unresolved |
|---|---|---|
| 0 | 0 | 12 |

All 12 properties: `unresolved`, failure_reason `INCOMPLETE`.

## Host-build-only caveat (read this first)

Aristotle **could not process the Rust for `target_os = "solana"`** ("An error occurred during the processing of the input Rust files, the team at Harmonic has been notified"). **Nothing was verified for the Solana build or the deployed program.**

Instead it checked the same source built for the **x86-64 Linux host (release profile)** and reports a complete machine-checked proof of every property P1-P12 **for that host build only**. Aristotle notes that neither crate has target-specific code and that the only code that differs between the builds is inside the Solana SDK crates (the syscalls behind `invoke_signed`, sysvar `get`, `sol_log`, `find_program_address`), whose behaviour is assumed in both builds anyway. It still states explicitly that this is not a proof about the Solana build, which is why the official rows stay unresolved. Do not describe the program as formally verified.

## Per-property results (host build only, under the assumptions below; none verified for Solana)

| property | host-build result (Aristotle's words, condensed) |
|---|---|
| P1 signature required | non-signing account 0 → `Err`, no account changes; after successful `unpack` with ≥2 accounts the error is `Custom(10)` |
| P2 PDA binding | wrong record address → `Custom(12)`, nothing changes (earlier checks assumed to pass) |
| P3 only the owner | on success keys/flags never change, only account 1's data and owner change, only accounts 0 and 1 change lamports |
| P4 Register creates | account 1 owned by `program_id`, exactly the 120 encoded record bytes, ≥ `minimum_balance(120)` lamports (uses SPEC assumption 3) |
| P5 Register not repeatable | `Custom(8)`, nothing changes; the code's test (`owner != system_program` or data non-empty) is **broader than SPEC's wording** |
| P6 Register funding | success implies account 0 held enough for the deposit; insufficient funds → `Custom(13)`, nothing changes (earlier checks assumed to pass for the `Custom(13)` half) |
| P7 Replace preserves | single-call preservation, plus a cross-transaction proof: from a state where every program-owned record has `updated_slot` ≤ current slot, under non-decreasing slots and A4, `updated_slot` never decreases |
| P8 Remove refunds | full balance refunded, record closed (uses SPEC assumption 3); cross-transaction proof that at a successful Remove the balance ≥ stored `deposit_lamports`, so the refund covers the deposit; equals it if balance = deposit |
| P9 owner check | `Custom(9)` / `Custom(7)` / `Custom(11)` as specified, nothing changes (earlier checks assumed to pass) |
| P10 record encoding | proved for `pack`/`unpack`; rests on Rust std functions behaving as documented (not verified) |
| P11 instruction encoding | proved for `pack`/`unpack`; same std assumption |
| P12 no panic / UB | for every call that **returns**, `process` and `process_instruction` have no UB and no panic. **Termination is not covered.** |

No property was refuted; no counterexamples; no bugs reported.

## Boundary and assumptions (verbatim scope from Aristotle)

- **Covered:** `process`, `process_instruction`, `load` and helpers, plus the interface parts the program calls (record and instruction `pack`/`unpack`, `validate_scheme_list`, `SchemeId` helpers, `RegistryError`'s `Display`).
- **Not covered:** the system program, the Merkle/inclusion code in `commitment.rs`, compute units, the deployed binary, Solana SDK and std function bodies, post-quantum signature checking (the program only stores commitments), and the Solana build itself.
- **Assumptions:** SPEC A1-A4. Solana SDK functions behave as documented (`invoke_signed`, `Rent::get`, `Clock::get`, `find_program_address`, `msg!`/`sol_log`, `AccountInfo::resize`/`assign`). Rust std (slices, iterators, `Vec`, formatting) behaves as documented. `accounts` is as the runtime delivers it (duplicate entries share one account; the runtime's `owner` reference may be written by `assign`). For P7/P8, a change by others under A4 means a `program_id`-owned account afterwards was owned by it before with the same data and no fewer lamports, or holds only zero bytes. Every Rust object is smaller than 2^56 bytes.
- **SPEC assumption 3** (no signing account is a record PDA of `program_id`) is used by P4, P8 and the P7/P8 cross-transaction proofs.
- Properties exist only as prose descriptions, not published Lean specifications.

## Question and option-2 note

- `ac5338e6-de3a-5c1a-bd39-95e1d74b081f` (2026-12-04 19:36 EST): how to report P2/P5/P9 when earlier checks pre-empt the stated error.
- Dev answered option 1 at 19:37 EST (the tool still shows that answer). Dev then switched to **option 2** by a message to the run at 19:41 EST.
- The run followed option 2: P2, P5, P6 (`Custom(13)` half) and P9 were stated and checked assuming every earlier check passes. **No property was refuted on wording alone.**

## Next steps (not taken; need dev's go)

Getting a Solana-target verdict needs Harmonic to fix the `target_os = "solana"` processing error, then a new billed run (`continue_run` or a fresh submission). Neither was started.
