# Post-quantum signatures and shred bandwidth

**Status: research, unaudited. Nothing here is deployed, and nothing on
Clawd Chain or Solana verifies Bunker envelopes today.** Clawd and
Musebook are not affiliated with Solana Labs, Anza, the Solana Foundation,
Anatoly Yakovenko or pump.fun.

Post-quantum (PQ) signatures are much larger than Ed25519 signatures, and
on Solana every byte in a block is cut into shreds and pushed through
Turbine. A recent public argument holds that bandwidth, not compute, is the
bottleneck for PQ Solana. This page checks that argument's arithmetic with
a reproducible model fed with measurements from 480 recent Solana mainnet
blocks, and shows how much Clawd's Bunker Mode design
**reduces** the extra bytes. It does not solve bandwidth for Solana: an
all-PQ network still needs more bytes per block, and transport work (wider
links, shred limits, better dissemination networks) is a separate problem.

Reproduce every number below with:

~~~sh
cargo run -p clawd-pq-bandwidth     # prints the tables on this page
cargo test -p clawd-pq-bandwidth    # pins them
# re-measure (read-only public RPC; takes ~10 min per 240 blocks):
python3 scripts/clawd/pq_bandwidth_sample.py 240 9000 "" raw.csv   # "" = current tip
python3 scripts/clawd/pq_bandwidth_summarize.py out.csv raw.csv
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
| slot time | 200 ms (400 ms for the user's figures) | Solana cut slot times from 400 ms to 200 ms in stages completed October 2026 ([solana.com/upgrades/alpenglow](https://solana.com/upgrades/alpenglow)); the sample below averaged ~217 ms per slot |
| Ed25519 | sig 64 B, pk 32 B | RFC 8032 |
| Falcon-512 | sig 666 B, pk 897 B | Falcon round-3 spec (sig is variable, ~666 B average); 666 B is the fixed padded length the `fn-dsa` crate emits. FN-DSA (FIPS 206) is not final |
| ML-DSA-44 | sig 2,420 B, pk 1,312 B | FIPS 204 |
| SLH-DSA-128s | sig 7,856 B, pk 32 B | FIPS 205 |
| SLH-DSA-128f | sig 17,088 B, pk 32 B | FIPS 205 |
| baseline block | 552 data shreds (median), 1,035 (p90) | **measured estimate** from 480 mainnet blocks, see [Mainnet measurement](#mainnet-measurement). The user's 685 is kept as a comparison set |
| PQ-eligible signatures per block | 490 (median), 728 (p90) | **measured** exactly from the same 480 blocks. The user's figures imply 508 (fitted: 507.2 from ML-DSA-44, 508.6 from SLH-DSA-128s) |

The scheme sizes are cross-checked against `SchemeId::signature_len` and
`public_key_len` in `clawd-pq-key-registry-interface` by a test.

Simplifications: data shreds = ceil(bytes / 963), coding shreds = data
shreds (32:32), no padding of partial FEC sets, no IP/UDP headers, no
repair traffic, other non-signature growth not modeled. Mainnet blocks no longer carry vote transactions (see below). Bandwidth
is "ingress" (every data and coding shred received once per slot) and
"ingress + retransmit" (twice that: across the whole network, every shred a
node receives was sent by another node, so average egress equals average
ingress; individual Turbine nodes differ widely).

## Mainnet measurement

**Sample.** 480 finalized blocks, slots 482,333,888 to 482,351,731, block
times 2026-12-16 20:16:36 to 21:21:09 UTC (15:16:36 to 16:21:09 ET), about
one block every 37 slots across the hour. Fetched with read-only
`getBlock` (`encoding: base64`, `maxSupportedTransactionVersion: 1`,
`transactionDetails: full`, finalized) from the public endpoint
`api.mainnet-beta.solana.com`. Three targeted slots had no block; the
sampler took the next slot. Raw per-block numbers:
[evidence/pq-bandwidth-mainnet-sample-20261216.csv](evidence/pq-bandwidth-mainnet-sample-20261216.csv)
([notes](evidence/pq-bandwidth-mainnet-sample-20261216.md)).

**Method.**
- Transactions and signatures are counted exactly from the serialized
  transactions (legacy/v0: compact-u16 signature count; v1: the header's
  `num_required_signatures`). 62 % of sampled transactions were v1.
- A vote transaction is one whose bytes contain the Vote program id. None
  of the 480 blocks contained one: vote transactions left mainnet blocks
  when Alpenglow activated on 2026-10-21 ([solana.com](https://solana.com/upgrades/alpenglow)).
  So "all" and "non-vote" columns are identical.
- **Data shreds are an estimate.** No public RPC method returns shreds per
  block (`getBlock` returns transactions, not entries or shreds), and we
  found no public per-slot shred metric. The estimate is: serialized
  transaction bytes + 48 bytes per entry (`num_hashes` u64, 32-byte hash,
  u64 transaction count), assuming one transaction per entry (the upper
  bound; 64 per entry gives ~4 % fewer shreds), divided by the 963-byte
  data shred body, rounded up. With Alpenglow, tick entries left the shred
  stream (same source), so no tick overhead is added.
- Caveat: Agave pads each shredded batch to whole 32-shred FEC sets (see
  the test at [ledger/src/shredder.rs](https://github.com/anza-xyz/agave/blob/72b2a37d06f51196fb9de09d8b67d605702a6d5d/ledger/src/shredder.rs#L310-L335),
  where 5 small entries make 32 data shreds). How many batches a leader
  flushes per block is not visible over RPC, so real shred counts are at
  least the padded single-batch figure and may be higher.

**Results (per block):**

| metric | median | mean | p90 | max |
|---|---:|---:|---:|---:|
| transactions | 465 | 492.6 | 709.2 | 1,116 |
| vote transactions | 0 | 0 | 0 | 0 |
| signatures, all | 490 | 523.9 | 727.9 | 4,078 |
| signatures, non-vote | 490 | 523.9 | 727.9 | 4,078 |
| serialized tx bytes | 509,606 | 579,182 | 961,736 | 1,888,847 |
| data shreds (estimate, 1 tx/entry) | 552 | 626.5 | 1,034.5 | 2,018 |
| data shreds (64 tx/entry) | 530 | 602.3 | 999.5 | 1,963 |
| data shreds (1 tx/entry, padded to 32) | 576 | 643.2 | 1,056 | 2,048 |

Signatures per transaction averaged 1.06; bytes per transaction 1,176.
Coding shreds equal data shreds under 32:32. The model uses the median
(552 shreds, 490 signatures) as its default and the p90 (1,035, 728) as a
busy-block case; p90 values are rounded up.

**Do the earlier assumptions hold?** Roughly, for signatures: 508 is 3.7 %
above the measured median (490) and 3 % below the mean (524). The 685-shred
baseline is 24 % above the measured median (552) and 9 % above the mean
(627), and well below the p90 (1,035). The bigger change is slot time:
at 200 ms, the same block needs twice the Mbps it did at 400 ms, so the
measured median today (53.7 Mbps ingress) is above the user's 400 ms
baseline in this model (33.3 Mbps) even though the block is smaller.

## Results

Parameter sets (entry bytes/data shred 963, data 1203 B + coding 1228 B on the wire, 32:32 FEC):

| set | baseline data shreds | PQ-eligible signatures | slot ms |
|---|---:|---:|---:|
| measured median | 552 | 490 | 200 |
| measured p90 | 1035 | 728 | 200 |
| user figures | 685 | 508 | 400 |

Mainnet sample: 480 blocks, slots 482333888..=482351731, ~217 ms/slot measured.

### Every eligible signature PQ (replacement model): measured median

| scenario | data shreds/block | ingress Mbps | ingress+retransmit Mbps |
|---|---:|---:|---:|
| today (Ed25519) | 552 | 53.7 | 107.4 |
| Falcon-512 (inline key) | 1299 | 126.3 | 252.6 |
| ML-DSA-44 (inline key) | 2403 | 233.7 | 467.3 |
| SLH-DSA-128s (inline key) | 4517 | 439.2 | 878.5 |
| SLH-DSA-128f (inline key) | 9215 | 896.1 | 1792.1 |
| Falcon-512 (32-byte key ref) | 859 | 83.5 | 167.1 |
| ML-DSA-44 (32-byte key ref) | 1751 | 170.3 | 340.5 |
| 16,384 data shreds | 16384 | 1593.2 | 3186.4 |
| 32,768 data shreds (Agave cap) | 32768 | 3186.4 | 6372.7 |

### Every eligible signature PQ (replacement model): measured p90

| scenario | data shreds/block | ingress Mbps | ingress+retransmit Mbps |
|---|---:|---:|---:|
| today (Ed25519) | 1035 | 100.6 | 201.3 |
| Falcon-512 (inline key) | 2145 | 208.6 | 417.2 |
| ML-DSA-44 (inline key) | 3784 | 368.0 | 735.9 |
| SLH-DSA-128s (inline key) | 6926 | 673.5 | 1347.0 |
| SLH-DSA-128f (inline key) | 13905 | 1352.1 | 2704.2 |
| Falcon-512 (32-byte key ref) | 1491 | 145.0 | 290.0 |
| ML-DSA-44 (32-byte key ref) | 2817 | 273.9 | 547.9 |
| 16,384 data shreds | 16384 | 1593.2 | 3186.4 |
| 32,768 data shreds (Agave cap) | 32768 | 3186.4 | 6372.7 |

### Every eligible signature PQ (replacement model): user figures

| scenario | data shreds/block | ingress Mbps | ingress+retransmit Mbps |
|---|---:|---:|---:|
| today (Ed25519) | 685 | 33.3 | 66.6 |
| Falcon-512 (inline key) | 1459 | 70.9 | 141.9 |
| ML-DSA-44 (inline key) | 2604 | 126.6 | 253.2 |
| SLH-DSA-128s (inline key) | 4796 | 233.2 | 466.4 |
| SLH-DSA-128f (inline key) | 9666 | 470.0 | 939.9 |
| Falcon-512 (32-byte key ref) | 1003 | 48.8 | 97.5 |
| ML-DSA-44 (32-byte key ref) | 1928 | 93.7 | 187.5 |
| 16,384 data shreds | 16384 | 796.6 | 1593.2 |
| 32,768 data shreds (Agave cap) | 32768 | 1593.2 | 3186.4 |

### User's figures vs this model at 400 ms

| | user | model shreds | model ingress Mbps | model +retransmit Mbps |
|---|---|---:|---:|---:|
| today | 685 shreds, ~60 Mbps | 685 | 33.3 | 66.6 |
| ML-DSA-44 | ~2,600 shreds | 2604 | 126.6 | 253.2 |
| SLH-DSA-128s | ~4,800 shreds, ~425 Mbps | 4796 | 233.2 | 466.4 |
| 16,384 cap | ~1.45 Gbps | 16384 | 796.6 | 1593.2 |

User's Mbps figures imply ~4380 B per data shred per slot; this model uses 2431 B ingress (data+coding) or 4862 B with retransmit.

### Bytes each PQ-signed signature adds

| scheme | replace, inline key | replace, key ref | hybrid, inline key | hybrid, key ref | hybrid, out-of-band |
|---|---:|---:|---:|---:|---:|
| Falcon-512 | 1467 | 602 | 1567 | 702 | 68 |
| ML-DSA-44 | 3636 | 2356 | 3736 | 2456 | 68 |
| SLH-DSA-128s | 7792 | 7792 | 7892 | 7892 | 68 |
| SLH-DSA-128f | 17024 | 17024 | 17124 | 17124 | 68 |

### Bunker Mode (hybrid, Ed25519 kept): measured median, 200 ms

| Bunker share | scheme / carriage | extra bytes/block | data shreds/block | ingress Mbps | +retransmit Mbps |
|---:|---|---:|---:|---:|---:|
| 1% | Falcon-512 / hybrid, inline key | 7678 | 560 | 54.5 | 108.9 |
| 1% | Falcon-512 / hybrid, key ref | 3439 | 556 | 54.1 | 108.1 |
| 1% | SLH-DSA-128s / hybrid, key ref | 38670 | 593 | 57.7 | 115.3 |
| 1% | Falcon-512 / hybrid, out-of-band | 333 | 553 | 53.8 | 107.5 |
| 5% | Falcon-512 / hybrid, inline key | 38391 | 592 | 57.6 | 115.1 |
| 5% | Falcon-512 / hybrid, key ref | 17199 | 570 | 55.4 | 110.9 |
| 5% | SLH-DSA-128s / hybrid, key ref | 193354 | 753 | 73.2 | 146.4 |
| 5% | Falcon-512 / hybrid, out-of-band | 1666 | 554 | 53.9 | 107.7 |
| 10% | Falcon-512 / hybrid, inline key | 76783 | 632 | 61.5 | 122.9 |
| 10% | Falcon-512 / hybrid, key ref | 34398 | 588 | 57.2 | 114.4 |
| 10% | SLH-DSA-128s / hybrid, key ref | 386708 | 954 | 92.8 | 185.5 |
| 10% | Falcon-512 / hybrid, out-of-band | 3332 | 556 | 54.1 | 108.1 |
| 100% | Falcon-512 / hybrid, inline key | 767830 | 1350 | 131.3 | 262.5 |
| 100% | Falcon-512 / hybrid, key ref | 343980 | 910 | 88.5 | 177.0 |
| 100% | SLH-DSA-128s / hybrid, key ref | 3867080 | 4568 | 444.2 | 888.4 |
| 100% | Falcon-512 / hybrid, out-of-band | 33320 | 587 | 57.1 | 114.2 |

Key ref instead of inline Falcon-512 key (measured median):

| Bunker share | bytes saved/block | vs. hybrid inline key |
|---:|---:|---:|
| 1% | 4239 | 55.2% |
| 5% | 21192 | 55.2% |
| 10% | 42385 | 55.2% |
| 100% | 423850 | 55.2% |

### Bunker Mode (hybrid, Ed25519 kept): measured p90, 200 ms

| Bunker share | scheme / carriage | extra bytes/block | data shreds/block | ingress Mbps | +retransmit Mbps |
|---:|---|---:|---:|---:|---:|
| 1% | Falcon-512 / hybrid, inline key | 11407 | 1047 | 101.8 | 203.6 |
| 1% | Falcon-512 / hybrid, key ref | 5110 | 1041 | 101.2 | 202.5 |
| 1% | SLH-DSA-128s / hybrid, key ref | 57453 | 1095 | 106.5 | 213.0 |
| 1% | Falcon-512 / hybrid, out-of-band | 495 | 1036 | 100.7 | 201.5 |
| 5% | Falcon-512 / hybrid, inline key | 57038 | 1095 | 106.5 | 213.0 |
| 5% | Falcon-512 / hybrid, key ref | 25552 | 1062 | 103.3 | 206.5 |
| 5% | SLH-DSA-128s / hybrid, key ref | 287268 | 1334 | 129.7 | 259.4 |
| 5% | Falcon-512 / hybrid, out-of-band | 2475 | 1038 | 100.9 | 201.9 |
| 10% | Falcon-512 / hybrid, inline key | 114077 | 1154 | 112.2 | 224.4 |
| 10% | Falcon-512 / hybrid, key ref | 51105 | 1089 | 105.9 | 211.8 |
| 10% | SLH-DSA-128s / hybrid, key ref | 574537 | 1632 | 158.7 | 317.4 |
| 10% | Falcon-512 / hybrid, out-of-band | 4950 | 1041 | 101.2 | 202.5 |
| 100% | Falcon-512 / hybrid, inline key | 1140776 | 2220 | 215.9 | 431.7 |
| 100% | Falcon-512 / hybrid, key ref | 511056 | 1566 | 152.3 | 304.6 |
| 100% | SLH-DSA-128s / hybrid, key ref | 5745376 | 7002 | 680.9 | 1361.7 |
| 100% | Falcon-512 / hybrid, out-of-band | 49504 | 1087 | 105.7 | 211.4 |

Key ref instead of inline Falcon-512 key (measured p90):

| Bunker share | bytes saved/block | vs. hybrid inline key |
|---:|---:|---:|
| 1% | 6297 | 55.2% |
| 5% | 31486 | 55.2% |
| 10% | 62972 | 55.2% |
| 100% | 629720 | 55.2% |

## Where this agrees with the user's figures, and where it does not

These compare the user's figures with the model at the user's 400 ms and
685/508 inputs; the measured inputs are above.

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
   the extra bytes scale linearly (tables above). For the measured median
   block (552 shreds, 490 signatures) at 10 % with Falcon-512 and key
   references, the model adds 34,398 B and 36 data shreds (552 to 588;
   53.7 to 57.2 Mbps ingress at 200 ms), versus 3,818,080 B (to 4,517
   shreds, 439 Mbps) if every signature were SLH-DSA-128s with inline keys.
   For the p90 block: 51,105 B, 1,035 to 1,089 shreds.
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
- The block inputs come from one hour of mainnet on 2026-12-16 (480
  blocks). Signature counts are exact; shred counts are an estimate from
  transaction bytes (see the caveats above) and can be higher in practice.
  Traffic varies by hour and day.
- The code is unaudited research. Do not protect funds with it.
