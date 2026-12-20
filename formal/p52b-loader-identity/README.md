# P5.2b — historical loader readback gate

This checks historical executable identity before attempting lifecycle
correspondence under the historical mainnet address. It does not authorize
a deployment or establish the correctness of the archived ELF.

P5.2a passed CI run 49627409785. Its one successful replacement used SDK
harness identity ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD under a
synthetic legacy-loader context. The historical deployment observation
instead names E47J9WGgbnTUE4fi5s9kfeq3cpgCGXV273itGNEA6weW and its
upgradeable ProgramData account 6t1r877ecxBE1aTwUoprFFiRDMNiqdkztDESeYigpiZT.
Do not substitute one identity for the other or conflate either with a
new candidate. Seed-derived addresses must be recomputed per program ID.

1. Retrieve the archived executable from approved historical run
   48706219776, not an arbitrary new build. The gate pins length and raw hash.
2. Retrieve getGenesisHash, JSON-RPC ID 1, and one finalized
   getMultipleAccounts request with JSON-RPC ID 2 and the program account
   first, then the ProgramData account. Use base64; archive full replies
   and record endpoint provenance independently. Repeat with a second
   trusted RPC endpoint. The script does not cryptographically authenticate a
   saved RPC response or infer that it was finalized.
3. In an isolated Python environment with solders==0.29.0, run
   python check_identity.py genesis.json accounts.json archived.so.
   A pass binds the exact archived bytes to the recorded account pair at
   the observed slot, while any different pointer, binary or nonzero
   trailing data fails. It is not a historical-state proof at the time
   of the original deployment.
4. Next reproduce register, replace, remove, freeze/authority policy where
   applicable, and reject/rollback paths at per-identity derived addresses.
   Require the same source, fixtures, loader scope, outputs and logs for
   the Rust, Lean and runtime runs. Keep exact artifact models separate
   from checked propositions.
5. Seal inputs and outputs in AXIOM, obtain fresh HADES replay by a separate
   reviewer, then rehearse the exact candidate on devnet. Do not sign or
   deploy a mainnet candidate without successful review and the operator's
   separate approval of the exact final transaction.

Unit tests use fabricated byte images and do not claim a live RPC result.
