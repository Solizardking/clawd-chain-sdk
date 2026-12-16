#!/usr/bin/env python3
"""Summarize raw getBlock samples into the evidence CSV used by clawd-pq-bandwidth.

RESEARCH. Input: raw CSVs written by pq_bandwidth_sample.py. Output: one CSV
with per-block numbers and estimated shreds, plus summary stats on stdout.
Data shreds are an ESTIMATE (no public RPC exposes shreds per block):
tx bytes + 48 B entry overhead per entry, / 963 B data shred body, rounded up.
"""
import csv, math, statistics, sys, datetime

BODY = 963          # Agave Data::SIZE_OF_BODY (shred/wire-format/src/constants.rs)
ENTRY = 48          # Entry overhead: num_hashes u64 + hash 32 + tx count u64
ENDPOINT = "api.mainnet-beta.solana.com"

def pct(a, p):
    a = sorted(a); k = (len(a) - 1) * p; f = math.floor(k); c = math.ceil(k)
    return a[f] + (a[c] - a[f]) * (k - f)

def main(out_path, *inputs):
    rows = []
    for f in inputs:
        rows += list(csv.DictReader(open(f)))
    rows.sort(key=lambda r: int(r["slot"]))
    out = []
    for r in rows:
        d = {k: int(v) for k, v in r.items()}
        tx, b = d["tx_count"], d["tx_bytes_all"]
        up = b + ENTRY * tx
        lo = b + ENTRY * math.ceil(tx / 64)
        d["entry_bytes_upper"] = up
        d["entry_bytes_lower"] = lo
        d["data_shreds_est"] = math.ceil(up / BODY)
        d["data_shreds_est_lower"] = math.ceil(lo / BODY)
        d["data_shreds_est_fec_padded"] = math.ceil(d["data_shreds_est"] / 32) * 32
        d["coding_shreds_est"] = d["data_shreds_est"]
        out.append(d)
    cols = ["rpc_endpoint", "slot", "block_time_unix", "block_time_utc"] + [
        k for k in out[0] if k not in ("slot", "block_time_unix")]
    with open(out_path, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(cols)
        for d in out:
            utc = datetime.datetime.fromtimestamp(d["block_time_unix"], datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
            w.writerow([ENDPOINT, d["slot"], d["block_time_unix"], utc] + [d[k] for k in cols[4:]])
    print("blocks", len(out))
    print("| metric | median | mean | p90 | max |")
    print("|---|---:|---:|---:|---:|")
    for k in ["tx_count", "vote_tx_count", "sigs_all", "sigs_nonvote", "tx_bytes_all",
              "data_shreds_est", "data_shreds_est_lower", "data_shreds_est_fec_padded"]:
        a = [d[k] for d in out]
        print(f"| {k} | {pct(a,.5):.1f} | {statistics.mean(a):.1f} | {pct(a,.9):.1f} | {max(a)} |")
    s = [d["slot"] for d in out]; t = [d["block_time_unix"] for d in out]
    print("slots", min(s), max(s), "ms/slot", round((max(t) - min(t)) * 1000 / (max(s) - min(s)), 1))

if __name__ == "__main__":
    main(*sys.argv[1:])
