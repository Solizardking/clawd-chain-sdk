# Clawd Chain roadmap

> 🦞 CLAWD Chain is entering its mainnet-first era.
> The mission: ship a production-ready Layer 1 with verifiable execution, secure consensus, and a progressive path toward post-quantum authorization.
> Mainnet first. Quantum resilience next.
> Built with Lean. Powered by $CLAWD.

This roadmap is phased, not dated. A phase is done when its exit criteria
are met, not when a calendar says so. Every item marked done is backed by
something in this repository (linked); everything else is open. Values
marked **TBD** have not been decided, and nothing here should be read as a
commitment to a number, a date, or a token allocation.

Legend: `[x]` done and evidenced in this repo · `[~]` in progress ·
`[ ]` not started.

---

## Phase 0: Where we are

Clawd Chain today is a **single-validator test network with no value**.
[POST-QUANTUM-PLAN.md §5a](POST-QUANTUM-PLAN.md) calls it a "Testnet chain,
no value", and it runs a public faucet. It is not a mainnet.

**Cluster** (from [`clawd-chain-cluster`](../clawd-chain-cluster) and the
README, values observed 2026-12-04):

- [x] Stock Agave 4.3.2 with Alpenglow, feature-set 3383571666 (no validator fork)
- [x] Genesis `BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP`, shred version 1106, native token CLAWD (9 decimals)
- [x] Alpenglow, transaction v1 (SIMD-0385, 4,096-byte transactions) and BLS vote-account keys active from slot 0
- [x] Public RPC, explorer, faucet, API and MCP endpoints (listed in the README)
- [x] One bootstrap validator (`G8n4…2HHR`); a second host is planned, not running ([POST-QUANTUM-PLAN.md §1](POST-QUANTUM-PLAN.md))

**Post-quantum key registry (Clawd format)**:

- [x] Live on Clawd Chain at `ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD` since 2026-12-04 ([§5a](POST-QUANTUM-PLAN.md)). Upgrade authority is a hot test wallet.
- [x] Live on Solana mainnet at `E47J9WGgbnTUE4fi5s9kfeq3cpgCGXV273itGNEA6weW` (deployment slot 479201716). Upgradeable.
- [x] Reproducible build: CI rebuilt source commit `331d7ab` in the pinned `solana-verifiable-build` image and matched the finalized mainnet ProgramData byte for byte (77,896 bytes, SHA-256 `b8630c65…518c`; [evidence](evidence/pq-registry-mainnet-reproduction.md), run 48706219776). This is build-to-deployment equality, not an audit, and no official Solana Verify attestation has been submitted.
- [x] Both deployments store commitments only. **Neither verifies a PQ signature on chain**; every write is authorized by an ordinary Ed25519 signature.

**Solana PQ Key Registry v1 support**:

- [x] [`clawd-pq-registry-v1-compat`](../clawd-pq-registry-v1-compat): v1 client, passes the official NIST and round-3 Falcon KATs, byte-exact with the official crates ([PQ-REGISTRY-V1-COMPAT.md](PQ-REGISTRY-V1-COMPAT.md))
- [x] [`clawd-pq-registry-v1-program`](../clawd-pq-registry-v1-program): v1 on-chain program, 22 Mollusk tests. **Not deployed**, placeholder program id, Mollusk only, unaudited.

**Formal and conformance work**:

- [x] Lean 4 model of the Clawd-format registry ([formal/](../formal), [FORMAL-VERIFICATION.md](FORMAL-VERIFICATION.md)) with a cross-language conformance runner over shared [vectors](../vectors)
- [x] CI audits theorem declarations against an axiom allowlist (83 declarations at model revision `43a1b13`, run 48870656577, per [pq-target-proof-handoff.md](evidence/pq-target-proof-handoff.md))
- [x] FN-DSA canonical verifier conformance in CI (23 synthetic vectors, run 48872356811; [PQ-HYBRID-ENGINE-GATES.md](PQ-HYBRID-ENGINE-GATES.md))
- [x] The model is hand-written. No proof yet ties it to the Rust source or the deployed bytes.

**Exit criteria for Phase 0** (already met): the cluster, both registry
deployments and the build reproduction are documented with on-chain
identifiers and CI evidence.

---

## Phase 1: Mainnet readiness

Goal: turn a single-operator test network into a chain other people can
safely run and hold value on.

### Validators and decentralization
- [ ] Second validator joins via gossip (`95.216.154.157:8000`, shred version 1106), follows the chain, and survives a bootstrap-node restart ([POST-QUANTUM-PLAN.md §7](POST-QUANTUM-PLAN.md))
- [ ] Independent operators beyond the founding team. Target count: **TBD**
- [ ] Validator onboarding guide: hardware, ports, keys, monitoring
- [ ] Documented validator software policy: stay on stock Agave releases unless a fork is justified ([§5](POST-QUANTUM-PLAN.md))

### Genesis and $CLAWD distribution
- [ ] Decide whether mainnet launches with a new genesis or continues the current ledger. **TBD**
- [ ] Publish a genesis and token-distribution plan for $CLAWD: total supply, allocations, vesting, inflation and fee parameters. **All TBD**; no numbers are set here.
- [ ] Faucet retired or kept test-only on mainnet. **TBD**

### Security and audits
- [ ] External security audit of every program that will hold value or gate authority, at minimum the PQ registry program(s)
- [ ] Upgrade authorities moved off hot wallets: the Clawd Chain registry's authority is a hot test wallet today ([§5a](POST-QUANTUM-PLAN.md)). Move to a hardware key or multisig, or make immutable. Custody of the mainnet authority (`66oxw61i668T5Xmypagw4CuF9H28zQg1juznR73dLQE1`) to be documented.
- [ ] Reproducible builds for every deployed program with `solana-verify`, plus the official verification PDA submitted by the authority ([evidence/README.md](evidence/README.md) lists the steps; not yet done)
- [ ] Secret scanning and dependency audit in CI

### Infrastructure hardening
- [ ] RPC: rate limits, multiple nodes, failover, published status page
- [ ] Explorer and API/MCP: availability targets and monitoring
- [ ] Faucet: abuse controls reviewed for mainnet (or removed)

### Operations
- [ ] Incident response runbook: on-call, severity levels, halt and restart procedure, public disclosure policy (complements [SECURITY.md](../SECURITY.md))
- [ ] Feature-gate policy: which gates are activated, how activation is proposed, a requirement that every validator runs software supporting a gate before activation ([§7](POST-QUANTUM-PLAN.md)), and stake-weighted support once there are several validators
- [ ] Docs consistency: retire the stale "no Solana deployment" line in [PQ-KEY-REGISTRY-INTEGRATION.md](PQ-KEY-REGISTRY-INTEGRATION.md) and the ⏳ status rows in [FORMAL-VERIFICATION.md](FORMAL-VERIFICATION.md) that current sources no longer leave open

### Launch checklist (exit criteria)
- [ ] At least the agreed minimum number of independent validators (**TBD**) running for an agreed soak period (**TBD**) with no unplanned halt
- [ ] Genesis and $CLAWD distribution plan published and reviewed
- [ ] Audits complete, blocking findings closed
- [ ] All value-bearing programs reproducibly verified, authorities hardened
- [ ] Incident response rehearsed at least once
- [ ] Feature-gate policy published

---

## Phase 2: Verifiable execution

Goal: prove that what runs on chain is what the Lean models describe.

- [x] Lean model and conformance vectors for the Clawd-format registry (Phase 0)
- [ ] Refresh [FORMAL-VERIFICATION.md](FORMAL-VERIFICATION.md): its table still marks `step_preserves_deposit_backed`, `readLe_leBytes`, `decode_encode`, `encode_decode`, `decode_wf` and `unpack_pack` as ⏳, while `formal/PqRegistry` now states them without `sorry`. Confirm with the CI axiom audit and update the table.
- [ ] Close the gaps the model leaves out: instruction decode before account checks, `NotEnoughAccountKeys`, system-program CPI failures, u64 overflow (lamports are `Nat`), PDA derivation (abstract), compute units
- [ ] Target-specific refinement ([pq-target-proof-handoff.md](evidence/pq-target-proof-handoff.md)): a Rust semantics for the Solana target bound to the historical build; a representation relation from the Rust state to the model (initial state, transition simulation, errors); an sBPF semantics relating the exact deployed ELF (`b8630c65…518c`) to source or model
- [ ] Third-party prover results: the archived Aristotle run left 0 proved, 0 refuted, 12 unresolved on the official property list. Re-run or replace, with independent review (tracked in issue #20)
- [ ] Extend models and vectors to the v1 registry program
- [ ] Conformance vectors gate every PR that touches a registry crate (several `pq-registry-*` workflows already run Lean and vectors; make them required checks on `main`)

**Exit criteria:** every value-bearing program has a model, a kernel-checked
refinement to its deployed bytecode (or a documented, reviewed gap list),
and conformance vectors as required CI checks.

---

## Phase 3: Secure consensus

Goal: consensus that a single operator cannot control.

- [x] Alpenglow active from slot 0, BLS12-381 votes and certificates (Phase 0)
- [ ] Document Alpenglow parameters in use on Clawd Chain and the reasoning for each. Values: **TBD** until read from the running cluster and recorded here
- [ ] Slashing: decide what is slashable and how, following upstream Agave where it exists. **TBD**
- [ ] Monitoring: vote latency, skipped slots, certificate formation, per-validator stake, alerting
- [ ] Stake-distribution threshold: no single operator controls enough stake to finalize or halt alone. Exact threshold: **TBD**
- [ ] Rehearse feature-gate activation across several validators before any gate goes live ([§7](POST-QUANTUM-PLAN.md))

**Exit criteria:** parameters published; monitoring and alerting live; stake
distribution meets the agreed threshold for an agreed period.

---

## Phase 4: Progressive post-quantum authorization

Goal: let wallets commit to PQ keys now and require PQ authorization later,
without breaking Ed25519 accounts. Order follows
[POST-QUANTUM-PLAN.md §5](POST-QUANTUM-PLAN.md): stay close to Anza's
published path rather than diverge in a private fork.

### Registry
- [x] Clawd-format registry live on Clawd Chain and Solana mainnet (Phase 0)
- [ ] Deploy the v1 registry program: real program id, run on `solana-test-validator`/LiteSVM, confirm `create_account_allow_prefund` on the target cluster, reproduce its hash with `solana-verify` on x86_64, audit ([PQ-REGISTRY-V1-COMPAT.md](PQ-REGISTRY-V1-COMPAT.md) "Still open")
- [ ] Migration path for Clawd-format records to v1 (keys must be re-derived; `clawd::v1_key_set_for` maps the default schemes)
- [ ] Adopt Anza's native registry and its feature gate when published, instead of maintaining a fork ([§5](POST-QUANTUM-PLAN.md))

### Wallet side
- [ ] Wallet key registration flow: derive, commit, register, read back, rotate ([PQ-KEY-REGISTRY-INTEGRATION.md](PQ-KEY-REGISTRY-INTEGRATION.md))
- [~] **Clawd Connect** Chrome extension ([wallet.lean.trading](https://wallet.lean.trading), Chrome Web Store) being updated with the latest Bunker Mode. The store listing on 2026-12-15 shows version 0.7.0 with Bunker Mode as an optional, off-by-default, unaudited devnet prototype that signs vault intents with a 3-of-3 PQ keyset (ML-DSA-65, FN-DSA-512, SLH-DSA-SHA2-128s) derived from the recovery phrase. The update in progress brings the current bunker-mode design:
  - vault policy modes: Normal, Bunker (frozen for the classical operator), DisengagePending and RecoveryPending
  - an M-of-N Ed25519 attester quorum co-signing every 3-of-3 approval
  - timelocked disengage and timelocked recovery, with a primary-quorum veto during the recovery delay
  - an on-chain receipt per approval publishing the full PQ public keys and signatures, so a bad approval is detectable and attributable

  **Trust boundary:** on-chain approval trusts the Ed25519 attester quorum. The vault does not verify ML-DSA or SLH-DSA on chain, and checks FN-DSA-512 only through an optional pinned verifier program. A colluding quorum can still apply an action, and an adversary who can forge Ed25519 can impersonate the quorum. Bunker Mode is not deployed to a public network, does not make a Solana account quantum-safe, and must not be presented as PQ custody until the hybrid release gates below pass ([PQ-HYBRID-AUTHORIZATION.md](PQ-HYBRID-AUTHORIZATION.md)).

### Hybrid policies
- [ ] Hybrid ed25519 + PQ authorization gate per the research spec ([PQ-HYBRID-AUTHORIZATION.md](PQ-HYBRID-AUTHORIZATION.md)): canonical message and vectors, pinned verifier, test-only gate in LiteSVM, independent review, then an approved devnet rehearsal with disposable keys
- [ ] Transport: measure a full v1 transaction carrying an FN-DSA payload (1,951 bytes fits under the 4,096-byte v1 limit on paper; not measured end to end — [PQ-HYBRID-ENGINE-GATES.md](PQ-HYBRID-ENGINE-GATES.md), [PQ-V1-OFFLINE-COMPATIBILITY.md](PQ-V1-OFFLINE-COMPATIBILITY.md))

### On-chain PQ signature verification
- [ ] Research a PQ verify precompile or syscall for Falcon-512 / ML-DSA-44 (item B in [§4](POST-QUANTUM-PLAN.md)), behind a feature gate
- [ ] Compute-budget measurements for on-chain verification; unmodified verifiers overflow the 4 KiB SBF stack today (bunker-mode measurements)
- [ ] Transaction size: SLH-DSA-128s signatures (7,856 B) do not fit 4,096-byte transactions; follow Anza on the new limit (item C)

### Emergency PQ migration
- [ ] Written plan for an Ed25519 break: freeze records registered before the break, stop accepting Ed25519, map addresses to registered PQ keys (Anza's Phase 1 model, [§2](POST-QUANTUM-PLAN.md)), coordinated halt and restart procedure
- [ ] Rehearse the plan on a test cluster with several validators

**Exit criteria:** v1 registry deployed and audited; a wallet registers PQ
keys end to end; a hybrid authorization gate passes independent review and
a devnet rehearsal; an emergency migration plan is written and rehearsed.
Until then, no Clawd component claims post-quantum custody.
