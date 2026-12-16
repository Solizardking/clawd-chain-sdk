# Bunker Mode and the Clawd Chain SDK

Bunker Mode is Clawd's cold-storage research track. It lives in two
repositories outside this SDK. This page says what each one is, how they
relate to the PQ key registry crates here, and what none of them claim.

**Status: prototype, unaudited, not deployed to any public network. Do not
hold real funds with any of it.**

## The pieces

| | what it is | where |
|---|---|---|
| Bunker Mode vault | 3-of-3 post-quantum approval policy (ML-DSA-65, FN-DSA-512, SLH-DSA-SHA2-128s), a Normal / Bunker / DisengagePending / RecoveryPending state machine with timelocks, an M-of-N Ed25519 attester quorum, and a receipt PDA that publishes every approval's PQ keys and signatures. Rust crates, an SBF vault program, LiteSVM tests and a wasm signer for Clawd Connect. | [Solizardking/bunker-mode](https://github.com/Solizardking/bunker-mode) (public, prototype, unaudited) |
| Bunkr | Static web app for Squads v4 multisigs ("bunkers") on Clawd Chain: create, fund, propose, approve and execute vault transfers with browser-wallet signing. Offline protocol-conformance tests. No post-quantum features. | [Solizardking/bunkr](https://github.com/Solizardking/bunkr), live testnet app at [bunkr-i6h0.onrender.com](https://bunkr-i6h0.onrender.com) |
| SDK Bunker envelope | Research encoding for Bunker operations: PQ signature or out-of-band evidence hash plus a 32-byte registry key reference; sign, verify, registry inclusion check, opt-in/threshold policy. Unaudited; nothing verifies it on chain. | [`clawd-pq-signatures::bunker`](../clawd-pq-signatures/src/bunker.rs), [PQ-BANDWIDTH.md](PQ-BANDWIDTH.md) |
| SDK evidence preflight | Offline script that cross-checks the SDK's unsigned hybrid research records and refuses any record that claims deployment, review or authorization. | [PR #58](https://github.com/Solizardking/clawd-chain-sdk/pull/58) |

## How it relates to the PQ key registry

The registry crates in this SDK
([`clawd-pq-key-registry-*`](../clawd-pq-key-registry-interface),
[`clawd-pq-registry-v1-compat`](../clawd-pq-registry-v1-compat)) publish a
commitment to an account's PQ public keys. They verify no PQ signatures.

A Bunker Mode vault holds three PQ public keys, one per scheme. ML-DSA-65
and SLH-DSA-SHA2-128s have v1 registry scheme IDs. v1 also has an FN-DSA
round-3 512 ID, but whether bunker-mode's FN-DSA-512 keys (`fn-dsa` 0.4.0)
encode the same way is untested. A vault owner could commit the keys to the
registry and let watchers check a receipt's keys against that commitment.
The SDK now has the client side of that link: `clawd-pq-signatures::bunker`
references a key by its 32-byte registry leaf hash and checks a resolved key
against a registry commitment with an inclusion proof. The bunker-mode vault
does not use it yet.

## Bandwidth: keeping PQ bytes off the hot path

PQ signatures are large, and every byte in a block becomes shreds. The SDK's
Bunker path is designed to **reduce** the extra bytes (research, unaudited,
not deployed; it does not solve PQ bandwidth for Solana):

- PQ evidence only on Bunker operations (opt-in or above a value threshold,
  `BunkerPolicy`); Ed25519 for everything else.
- Falcon-512 recommended for size (666-byte signature), SLH-DSA-SHA2-128s
  as the conservative fallback (`recommended_scheme`).
- Keys referenced by their 32-byte registry leaf hash instead of carried in
  full: 865 bytes saved per Falcon-512 signature.
- An optional 68-byte out-of-band envelope that carries only a hash of the
  signature. This moves trust to whoever fetches and checks it.

A reproducible model (`cargo run -p clawd-pq-bandwidth`) puts the median
block from a 480-block mainnet sample (552 estimated data shreds, 490
signatures) at 588 data shreds when 10 % of signatures are Bunker
Falcon-512 signatures with key references. Signatures are counted exactly;
shreds are estimated from transaction bytes. Method, sources,
per-block aggregation and trust caveats:
[PQ-BANDWIDTH.md](PQ-BANDWIDTH.md).

## Trust boundary

- On chain, the vault trusts the Ed25519 attester quorum. It never
  verifies ML-DSA or SLH-DSA, and checks FN-DSA-512 only through an
  optional pinned verifier program. Unmodified verifiers overflow the
  4 KiB SBF stack.
- A colluding quorum can still apply an action. The receipt makes that
  detectable and attributable, not impossible.
- Attesters, operator and fee payer are classical Ed25519 keys, so a
  quantum adversary can impersonate the quorum. Bunker Mode does not make
  a Solana account quantum-safe.
- FN-DSA-512 is pre-standard.

See [ROADMAP.md](ROADMAP.md) (Wallet side) and
[PQ-HYBRID-AUTHORIZATION.md](PQ-HYBRID-AUTHORIZATION.md) for the release
gates. The next milestone is an isolated FN-DSA-only devnet rehearsal with
a pinned verifier and disposable test funds, after independent review.
