# PQ bandwidth mainnet sample, 2026-12-16

Raw data for the measured inputs in [`clawd-pq-bandwidth`](../../clawd-pq-bandwidth)
and [PQ-BANDWIDTH.md](../PQ-BANDWIDTH.md). Research; not a protocol measurement.

- File: [pq-bandwidth-mainnet-sample-20261216.csv](pq-bandwidth-mainnet-sample-20261216.csv), one row per block
- Endpoint: `api.mainnet-beta.solana.com` (public, no API key), read-only `getBlock`
  with `encoding: base64`, `maxSupportedTransactionVersion: 1`, `transactionDetails: full`, `rewards: false`, commitment `finalized`
- Blocks: 480, slots 482,333,888 to 482,351,731, one target every 37 slots (next slot taken if a target had no block; 3 times)
- Block times: 2026-12-16T20:16:36Z to 2026-12-16T21:21:09Z (15:16:36 to 16:21:09 ET)
- Scripts: `scripts/clawd/pq_bandwidth_sample.py` (fetch) and `scripts/clawd/pq_bandwidth_summarize.py` (this CSV and the stats)

Columns:

| column | meaning |
|---|---|
| `sigs_*`, `tx_count`, `tx_bytes_*` | exact, from the serialized transactions |
| `vote_*` | transactions whose bytes contain the Vote program id (all zero: votes left blocks with Alpenglow) |
| `legacy_v0_txs`, `v1_txs` | transaction format counts |
| `failed_txs` | transactions with `meta.err` set (still in the block) |
| `entry_bytes_upper` / `_lower` | tx bytes + 48 B per entry, at 1 or 64 transactions per entry |
| `data_shreds_est` | **estimate**: ceil(entry_bytes_upper / 963) |
| `data_shreds_est_lower` | same at 64 transactions per entry |
| `data_shreds_est_fec_padded` | `data_shreds_est` rounded up to a whole 32-shred FEC set |
| `coding_shreds_est` | equals `data_shreds_est` (32:32) |

No public RPC exposes shreds per block, so every shred column is an estimate; see the caveats in PQ-BANDWIDTH.md.
