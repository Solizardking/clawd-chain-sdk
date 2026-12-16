# Post-quantum signatures and shred bandwidth

**Status: research, unaudited. Nothing here is deployed, and nothing on
Clawd Chain or Solana verifies Bunker envelopes today.** Clawd and
Musebook are not affiliated with Solana Labs, Anza, the Solana Foundation,
Anatoly Yakovenko or pump.fun.

Post-quantum (PQ) signatures are much larger than Ed25519 signatures, and
on Solana every byte in a block is cut into shreds and pushed through
Turbine. A recent public argument holds that bandwidth, not compute, is the
bottleneck for PQ Solana. This page checks that argument's arithmetic with
a reproducible model and shows how much Clawd's Bunker Mode design
**reduces** the extra bytes. It does not solve bandwidth for Solana: an
all-PQ network still needs more bytes per block, and transport work (wider
links, shred limits, better dissemination networks) is a separate problem.

Reproduce every number below with:

~~~sh
cargo run -p clawd-pq-bandwidth     # prints the tables on this page
cargo test -p clawd-pq-bandwidth    # pins them
~~~

Code: [`clawd-pq-bandwidth`](../clawd-pq-bandwidth) (model) and
[`clawd-pq-signatures::bunker`](../clawd-pq-signatures/src/bunker.rs)
(envelope encoding, signing, verification, policy).

## Parameters and sources

| parameter | value | source |
|---|---|---|
| data shred size on the wire | 1,203 B | Agave `SIZE_OF_DATA_PAYLOAD`, [shred/wire-format/src/constants.rs](https://github.com/anza-xyz/agave/blob/72b2a37d06f51196fb9de09d8b67d605702a6d5d/shred/wire-format/src/constants.rs) at commit `72b2a37` (master on 2026-12-16) |
| coding shred size on the wire | 1,228 B | same file, `SIZE_OF_CODE_PAYLOAD` (1,232-byte packet minus 4-byte repair nonce) |
| ledger bytes per data shred | 963 B | same file, `Data::SIZE_OF_BODY`: 1,203 minus 88 B headers, 32 B chained Merkle root, 6 x 20 B Merkle proof (899 B if resigned) |
| FEC set | 32 data : 32 coding | same file, `DATA_SHREDS_PER_FEC_BLOCK` / `CODING_SHREDS_PER_FEC_BLOCK` |
| per-slot data shred cap | 32,768 (coding: same) | Agave [cost-model/src/shred_limit.rs](https://github.com/anza-xyz/agave/blob/72b2a37d06f51196fb9de09d8b67d605702a6d5d/cost-model/src/shred_limit.rs), `DEFAULT_MAX_DATA_SHREDS_PER_SLOT` |
| slot time | 400 ms | commonly cited target; real slots vary |
| Ed25519 | sig 64 B, pk 32 B | RFC 8032 |
| Falcon-512 | sig 666 B, pk 897 B | Falcon round-3 spec (sig is variable, ~666 B average); 666 B is the fixed padded length the `fn-dsa` crate emits. FN-DSA (FIPS 206) is not final |
| ML-DSA-44 | sig 2,420 B, pk 1,312 B | FIPS 204 |
| SLH-DSA-128s | sig 7,856 B, pk 32 B | FIPS 205 |
| SLH-DSA-128f | sig 17,088 B, pk 32 B | FIPS 205 |
| baseline block | 685 data shreds | **user-supplied figure, not verified here** |
| PQ-eligible signatures per block | 508 | **ASSUMPTION, fitted**: the count that reproduces both user shred figures (507.2 from ML-DSA-44, 508.6 from SLH-DSA-128s). Not measured from real blocks |

The scheme sizes are cross-checked against `SchemeId::signature_len` and
`public_key_len` in `clawd-pq-key-registry-interface` by a test.

Simplifications: data shreds = ceil(bytes / 963), coding shreds = data
shreds (32:32), no padding of partial FEC sets, no IP/UDP headers, no
repair traffic, votes and other non-signature growth not modeled. Bandwidth
is "ingress" (every data and coding shred received once per slot) and
"ingress + retransmit" (twice that: across the whole network, every shred a
node receives was sent by another node, so average egress equals average
ingress; individual Turbine nodes differ widely).

## Results

Parameters: baseline 685 data shreds/block (user figure), 508 PQ-eligible signatures/block (ASSUMPTION, fitted), 963 entry bytes/data shred, data 1203 B + coding 1228 B on the wire, 32:32 FEC, 400 ms slots.

### Shreds and bandwidth, every eligible signature PQ (replacement model)

| scenario | data shreds/block | ingress Mbps (data+coding) | ingress+retransmit Mbps | user's figure |
|---|---:|---:|---:|---|
| today (Ed25519) | 685 | 33.3 | 66.6 | 685 shreds, ~60 Mbps |
| Falcon-512 (inline key) | 1459 | 70.9 | 141.9 | not given |
| ML-DSA-44 (inline key) | 2604 | 126.6 | 253.2 | ~2,600 shreds |
| SLH-DSA-128s (inline key) | 4796 | 233.2 | 466.4 | ~4,800 shreds, ~425 Mbps |
| SLH-DSA-128f (inline key) | 9666 | 470.0 | 939.9 | not given |
| Falcon-512 (32-byte key ref) | 1003 | 48.8 | 97.5 | - |
| ML-DSA-44 (32-byte key ref) | 1928 | 93.7 | 187.5 | - |
| 16,384 data shreds (user's cap) | 16384 | 796.6 | 1593.2 | ~1.45 Gbps |
| 32,768 data shreds (Agave cap) | 32768 | 1593.2 | 3186.4 | - |

User's Mbps figures imply these wire bytes per data shred per slot:
- today: 4380 B (this model: 2431 B ingress, 4862 B with retransmit)
- SLH-DSA-128s: 4427 B (this model: 2431 B ingress, 4862 B with retransmit)
- 16,384 cap: 4425 B (this model: 2431 B ingress, 4862 B with retransmit)

### Bytes each PQ-signed signature adds

| scheme | replace, inline key | replace, key ref | hybrid, inline key | hybrid, key ref | hybrid, out-of-band |
|---|---:|---:|---:|---:|---:|
| Falcon-512 | 1467 | 602 | 1567 | 702 | 68 |
| ML-DSA-44 | 3636 | 2356 | 3736 | 2456 | 68 |
| SLH-DSA-128s | 7792 | 7792 | 7892 | 7892 | 68 |
| SLH-DSA-128f | 17024 | 17024 | 17124 | 17124 | 68 |

### Bunker Mode: only a share of signatures carry PQ (hybrid, Ed25519 kept)

| Bunker share | scheme / carriage | extra bytes/block | data shreds/block | ingress Mbps |
|---:|---|---:|---:|---:|
| 1% | Falcon-512 / hybrid, inline key | 7960 | 694 | 33.7 |
| 1% | Falcon-512 / hybrid, key ref | 3566 | 689 | 33.5 |
| 1% | SLH-DSA-128s / hybrid, key ref | 40091 | 727 | 35.3 |
| 1% | Falcon-512 / hybrid, out-of-band | 345 | 686 | 33.4 |
| 5% | Falcon-512 / hybrid, inline key | 39801 | 727 | 35.3 |
| 5% | Falcon-512 / hybrid, key ref | 17830 | 704 | 34.2 |
| 5% | SLH-DSA-128s / hybrid, key ref | 200456 | 894 | 43.5 |
| 5% | Falcon-512 / hybrid, out-of-band | 1727 | 687 | 33.4 |
| 10% | Falcon-512 / hybrid, inline key | 79603 | 768 | 37.3 |
| 10% | Falcon-512 / hybrid, key ref | 35661 | 723 | 35.2 |
| 10% | SLH-DSA-128s / hybrid, key ref | 400913 | 1102 | 53.6 |
| 10% | Falcon-512 / hybrid, out-of-band | 3454 | 689 | 33.5 |
| 100% | Falcon-512 / hybrid, inline key | 796036 | 1512 | 73.5 |
| 100% | Falcon-512 / hybrid, key ref | 356616 | 1056 | 51.3 |
| 100% | SLH-DSA-128s / hybrid, key ref | 4009136 | 4849 | 235.8 |
| 100% | Falcon-512 / hybrid, out-of-band | 34544 | 721 | 35.1 |

### Bytes saved per block by a 32-byte key ref instead of the inline Falcon-512 key (hybrid)

| Bunker share | bytes saved/block | vs. hybrid inline key |
|---:|---:|---:|
| 1% | 4394 | 55.2% |
| 5% | 21971 | 55.2% |
| 10% | 43942 | 55.2% |
| 100% | 439420 | 55.2% |

## Where this agrees with the user's figures, and where it does not

- **Shred counts agree.** With 508 signatures per block whose PQ signature
  and PQ public key replace Ed25519's, the model gives 2,604 data shreds
  for ML-DSA-44 (user: ~2,600) and 4,796 for SLH-DSA-128s (user: ~4,800).
  The 508 is fitted to those two figures, so this shows the figures are
  consistent with each other, not that 508 is the real count.
- **Mbps differ by method.** The user's Mbps figures imply about 4.4 KB of
  wire traffic per data shred per slot (60 Mbps / 685, 425 / 4,800,
  1.45 Gbps / 16,384). One data plus one coding shred is 2,431 B, so this
  model gives 33 Mbps ingress today, or 67 Mbps counting retransmission
  too. The user's 60 Mbps sits between the two. We do not know the exact
  method behind it; the ratios between the user's figures match ours.
- **The shred cap.** The user cites a 16,384 shred limit. Agave master at
  the commit above caps a slot at 32,768 data shreds (and as many coding
  shreds). The table shows both. Either way, the linear model puts a full
  16,384-data-shred block near 0.8 Gbps ingress and 1.6 Gbps with
  retransmission.

## Bunker Mode: fewer PQ bytes on the shred path

Bunker Mode is hybrid: Ed25519 stays on every transaction and a Bunker
envelope is added only to Bunker operations. Four choices reduce bytes:

1. **PQ only on Bunker operations.** `BunkerPolicy` marks an operation as
   Bunker when the owner opts in or its value is at or above a threshold.
   Everything else stays Ed25519-only. At a 1 %, 5 % or 10 % Bunker share
   the extra bytes scale linearly (table above). At 10 % with Falcon-512
   and key references, the model adds 35,661 B and 38 data shreds per
   block (685 to 723), versus 3,958,336 B (to 4,796 shreds) if every
   eligible signature were SLH-DSA-128s with inline keys.
2. **Falcon-512 first, SLH-DSA as fallback.** `recommended_scheme()`
   prefers Falcon-512 (smallest signature here), then
   SLH-DSA-SHA2-128s (hash-based, conservative, but 7,856 B), then
   ML-DSA-44. Falcon is pre-standard (FN-DSA draft) and harder to
   implement safely; that is why SLH-DSA stays as the fallback.
3. **Keys by registry reference.** The envelope carries the 32-byte
   registry leaf hash of the PQ public key, never the key. For Falcon-512
   that saves 865 B per Bunker signature, 55 % of a hybrid inline-key
   envelope. It saves nothing for SLH-DSA, whose key is already 32 B. The
   verifier still needs the full key once, from a key directory or the
   owner, and can check it against the owner's registry commitment with an
   inclusion proof (`verify_key_in_registry`). The registry stores the
   commitment only; it does not store keys or verify PQ signatures.
4. **Optional out-of-band evidence (research).** Covered next.

Envelope format (`clawd_pq_signatures::bunker`):

~~~text
version:u8 = 1 | kind:u8 | scheme:u16 LE | key_ref:[u8;32] | body
kind 0 inline:      body = PQ signature (exactly the scheme's length)
kind 1 out-of-band: body = evidence_hash:[u8;32]
signed message   = "clawd-bunker-v1:msg" || SHA-256(tx message)
evidence_hash    = SHA-256("clawd-bunker-v1:evidence" || scheme || key_ref
                           || SHA-256(tx message) || sig_len:u32 || sig)
~~~

Sizes: 702 B inline Falcon-512, 7,892 B inline SLH-DSA-128s, 68 B
out-of-band for any scheme.

## Off the shred path: evaluated, not built

### Out-of-band evidence

The transaction carries a 68-byte envelope; the PQ signature travels some
other way (a separate gossip topic, an archive, the counterparty). The
encoding, signing and verification are implemented and tested; no
transport, attester or on-chain consumer is.

Trust caveats:

- **Availability.** If the signature is withheld, nobody can check it.
  Whoever acts on the envelope must fetch and verify the signature first,
  or trust someone who did.
- **Attestation moves trust.** If a committee attests "we checked the
  signature", security rests on that committee. If the committee signs
  with Ed25519, a quantum adversary who can forge Ed25519 can forge the
  attestation too, which is the same limit Bunker Mode's attester quorum
  already has (see [BUNKER-MODE.md](BUNKER-MODE.md)).
- **Consensus does not check it.** Validators replaying the block see a
  hash, not a verified PQ signature. This is evidence for watchers and
  counterparties, not protocol-level authorization.

### Per-block aggregation with a succinct proof

The idea: a prover checks every Bunker signature in a block and posts one
proof, so the block carries one proof instead of N signatures.

Caveats:

- Widely used small-proof systems based on pairings or discrete logs are
  not quantum-safe, which defeats the purpose. Hash-based proof systems
  are the plausible PQ option, but their proofs are not small; whether one
  proof beats N Falcon signatures depends on N and the proof system. We
  have not measured it and the model does not assume a proof size.
- Proving PQ signature verification adds prover latency that has to fit
  slot timing, plus a new trusted component (the prover software and
  circuit) that needs its own review.
- The proof needs the signatures as witness, so the availability caveat
  above still applies.

We document this as a research direction only.

## What this does not claim

- It does not make Solana or any Solana account quantum-safe; Ed25519
  still authorizes every transaction.
- It does not solve PQ bandwidth for Solana. It reduces the extra bytes
  for a design where only some operations carry PQ evidence.
- The model is arithmetic over stated inputs. The 685-shred baseline is a
  user-supplied figure and the 508 signatures per block is fitted; measure
  both from real blocks before relying on any number here.
- The code is unaudited research. Do not protect funds with it.
