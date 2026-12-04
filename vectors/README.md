# Shared test vectors

Byte-exact JSON vectors for implementations outside Rust, primarily the Lean
client (`lean-solana-client`). Conventions: lowercase hex strings with a
`_hex` suffix, integers little-endian on the wire, base58 only where a
`_base58` suffix says so. All values come from fixed byte patterns that
control nothing.

| file | covers | needs |
|---|---|---|
| `pq-key-registry-v1.json` | leaf hashes, Merkle roots, authority-bound commitments, inclusion proofs, `Register`/`Replace`/`Remove` instruction data, 120-byte record encoding, record PDA, invalid instruction data | SHA-256 (PDA additionally needs SHA-256 + Ed25519 curve check) |
| `pq-signatures-v1.json` | HKDF-SHA512 seed derivation per scheme; public keys and deterministic signatures for Falcon-512, SLH-DSA-SHA2-128s, SLH-DSA-SHAKE-128s, ML-DSA-44 | HMAC-SHA512 for derivation; the scheme itself to verify |

Status: **experimental**. The registry format is a Clawd proposal written
before Anza published its PQ Key Registry format and may change. The Falcon
public key depends on `fn-dsa` 0.4's keygen given a seeded RNG, which is not
standardized.

Regenerate from Rust (any change shows up as a diff):

```sh
CLAWD_REGEN_VECTORS=1 cargo test -p clawd-pq-key-registry-interface --test vectors
CLAWD_REGEN_VECTORS=1 cargo test -p clawd-pq-signatures --features all-schemes --test vectors
```

Independent check (Python stdlib only; recomputes every hash, proof, byte
string and HKDF output from the JSON):

```sh
python3 scripts/clawd/check_vectors.py
```

## Registry construction (summary)

```text
leaf   = SHA256("clawd-pqkr-v1:leaf" || scheme_id:u16 || pk_len:u32 || pk)
node   = SHA256("clawd-pqkr-v1:node" || left || right)
root   = binary tree over leaves sorted by scheme_id; odd node carried up unchanged
commit = SHA256("clawd-pqkr-v1:root" || authority:32 || key_count:u8 || root)
proof  = index:u8 || key_count:u8 || n:u8 || n * (sibling_is_left:u8 || sibling:32)
```
