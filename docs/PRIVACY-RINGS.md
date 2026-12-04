# Solana Privacy Rings and Clawd Chain

*Written 2026-12-04. Sources: Helius docs (Privacy Rings overview,
architecture, UTXO and encryption concepts, API reference OpenAPI 0.51.2),
the public `helius-labs/privacy-rings` repository listing (Apache-2.0), and
feature accounts read from Clawd Chain's public RPC on 2026-12-04. Items not
backed by these are marked **unknown**.*

## 1. What this SDK supports now

`clawd-privacy-rings` is a typed client for the Privacy Rings **indexer**
JSON-RPC API:

| method | purpose |
|---|---|
| `getEncryptedUtxosByTags` | encrypted outputs by view tag or ring (paginated) |
| `getShieldedTransactionsByTags` | shielded history by view tag or ring (paginated) |
| `getShieldedTransactionsBySignature` | shielded events in one Solana transaction |
| `getShieldedTransactionsByNullifiers` | transactions that spent given nullifiers (paginated) |
| `getMerkleProofs` | inclusion proofs for state-tree commitments |
| `getNonInclusionProofs` | non-inclusion proofs for nullifiers |
| `getUserRecords` | public shielded-address registrations |

It handles the API's rules: one request per POST to `{base}/{method}` with
`method` matching the path, `error` checked before `result` even on HTTP 200,
`-32016` (indexer behind, with `error.data.contextSlot`) and 429/5xx marked
retryable, client-side bounds (limit 1–1,000, ≤1,000 tags/nullifiers/leaves,
1–100 owners, empty tags require `ringProgramId`), base58/base64 decoding with
length checks, pagination via `collect_pages`. The API key is redacted from
`Debug` output and errors (`reqwest` errors are stripped of their URL).

`Endpoint::custom(base)` points it at any indexer, so a future Clawd Chain
privacy indexer needs no client change.

Verified on 2026-12-04 against Helius mainnet (3 reads): the documented test
tag `5Vt1Mnq2b9ynV1EMXS564i5ZDuNudxm8ZG7yCXfH55M` returns 2 transactions
(slot 467025476, leaf 3554; slot 467025494, leaves 3555–3556) on state tree
`777pvSGe5LaBd9nCczvE2FXEauiwtfGJ5XRpjKyniGor`; the signature lookup and a
32-node inclusion proof for leaf 3555 parsed into the types.

Out of scope: decryption, nullifier tracking, proof generation, building
deposit/transfer/withdraw transactions. Helius' `spr-client` (Rust, 0.10.0 on
crates.io) and `@heliuslabs/spr` (TypeScript) cover wallet flows on Solana.

## 2. Today: Helius indexes Solana only

Helius' indexer covers Solana mainnet and devnet. **No Privacy Rings
programs, state trees or indexer exist on Clawd Chain**, and nothing in this
SDK changes that. Commitments and nullifiers are specific to the network
that indexed them.

## 3. What native Privacy Rings on Clawd Chain would take

From Helius' architecture docs, the system has these parts:

| part | role | in `helius-labs/privacy-rings` |
|---|---|---|
| Solana Privacy Program (SPP) | verifies Groth16 proofs and applies private state transitions | `programs/shielded-pool` |
| User registry program | public shielded-address records (`getUserRecords`) | `programs/user-registry` |
| State Merkle tree accounts | commitments (UTXO hashes) as BN254 field elements | created by the program |
| SPL interface / pools | hold the public side of deposited assets | part of SPP |
| Indexer ("Photon") | serves encrypted UTXOs, history and proofs (this API) | `services/photon`, `services/rpc-http` |
| Prover | Groth16 proofs, local or server (Helius uses GPUs) | `prover/server`, `prover/tee` |
| Forester | maintains the state trees | **unknown** where it lives in the repo |
| Custom Ring programs, relayer, Ring RPC | compliance, anonymous txs, delegated decryption | Custom Rings are in audit, target mainnet Q4 2026 |

A Clawd Chain deployment would need, in order:

1. **Runtime prerequisites.** Groth16 over BN254 and Poseidon need the
   alt_bn128 and Poseidon syscalls. On Clawd Chain `enable_alt_bn128_syscall`,
   `enable_alt_bn128_compression_syscall`, `enable_alt_bn128_g2_syscalls`,
   `alt_bn128_little_endian` and `enable_poseidon_syscall` are all active
   from slot 0 (read 2026-12-04). Transaction v1 is active, and Helius sizes a
   typical 2-in/4-out confidential transfer at 1,279 bytes, within 4,096.
   Compute-unit headroom on Clawd Chain for a Groth16 verify: **unknown**,
   needs a test.
2. **Programs.** Build and deploy `shielded-pool` and `user-registry` under
   Clawd-owned program ids. **Unknown:** whether program ids, tree
   addresses or circuit constants are hard-coded for Solana; whether the
   Groth16 verifying keys can be reused (they are circuit-specific; reusing
   them means trusting Helius' setup for those circuits); whether SPL Token
   and Token-2022 are deployed on Clawd Chain for the SPL interface. Native
   CLAWD would take the role SOL has (the UTXO `asset` for SOL is
   `Address::default()`).
3. **Audits.** The repository includes v1 audit reports from Certora,
   OtterSec and zkSecurity. They cover Helius' deployment of v1; a fork or
   redeployment with changes is not covered.
4. **State trees and a forester** running against Clawd Chain.
5. **Indexer.** Run `services/photon` and `services/rpc-http` against Clawd
   Chain's RPC (e.g. behind `rpc.clawdchain.trade` or a dedicated host).
   Point `clawd-privacy-rings` at it with `Endpoint::custom`.
6. **Prover.** Local proving in wallets, or a prover server.
7. **Wallet support.** Wallets would need to accept Clawd Chain's RPC,
   program ids and indexer URL. **Unknown** whether `spr-client` allows
   overriding program ids.

Everything above is reversible except deposits users make; nothing should go
live before steps 1–6 pass on a local test validator.

## 4. How it interacts with the post-quantum plan

Privacy Rings use classical cryptography throughout:

| component | primitive (from Helius docs) | quantum impact |
|---|---|---|
| Transaction authorization | the owner's Ed25519 key | covered by the PQ Key Registry path (see POST-QUANTUM-PLAN.md) |
| Viewing / encryption | X25519 viewing key, AES | **harvest-now-decrypt-later:** ciphertexts stored on chain today become readable once X25519 falls, exposing amounts and history after the fact |
| Proofs | Groth16 over BN254 | pairing-based. A quantum attacker could forge proofs (soundness), which in a shielded pool means minting value that can't be seen. Groth16's zero-knowledge property does not depend on the hardness assumption, so past proofs don't leak witnesses |
| Commitments, trees | Poseidon over BN254 | hash-based; not broken by Shor's algorithm |

Consequences for Clawd Chain:

* Registering PQ keys protects the **spend authorization** of a ring
  account's owner key, not the **confidentiality** of its history.
* A PQ-safe privacy system would need PQ (or hybrid X25519 + ML-KEM)
  encryption of outputs and a proof system whose soundness doesn't rest on
  pairings (hash-based / STARK-style). Helius has not published plans for
  either as far as these sources show: **unknown**.
* BN254 also sits below 128-bit classical security after the 2016 extended
  tower number field sieve improvements; this is a known, accepted trade-off
  across Solana's alt_bn128 ecosystem, but worth noting for long-lived
  confidentiality.

## 5. Suggested order for Clawd Chain

1. Use `clawd-privacy-rings` against Helius for Solana-side tooling now.
2. Do a read-only feasibility pass on `helius-labs/privacy-rings`
   (hard-coded ids, CU usage, verifying keys, license terms of
   THIRD_PARTY_NOTICES) before committing to a deployment.
3. Run the full stack on a local test validator with Clawd Chain's feature
   set.
4. Only then decide on a Clawd Chain deployment, and state the quantum
   limits above to users plainly.
