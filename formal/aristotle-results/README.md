# Aristotle results: clawd-pq-key-registry (run 53cc44c7)

- `get_run.json`: final run status and Aristotle's summary, verbatim.
- `list_properties.json`: the 12 stated properties (P1-P12) with official results, verbatim.
- `download/`: the project's published files from `create_download`, unpacked. Aristotle published nothing new: the sources are identical to the submitted bundle. The only added files are `ARISTOTLE_SUMMARY.md` (same text as the run summary), `README.md` (Aristotle citation note) and `SepLogic/` (Aristotle's Lean separation-logic support library).
- `ARCHIVE-SHA256`: sha256 of the downloaded archive.

Official outcome: COMPLETE_WITH_ERRORS ("Review Suggested"); 0 proved, 0 refuted, 12 unresolved (INCOMPLETE).
Aristotle could not process the Rust for `target_os = "solana"`. It proved P1-P12 only for the x86-64 Linux host release build, which is **not** a proof about the Solana build or the deployed program. See ../aristotle-bundle/RECORD.md.
