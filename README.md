# clawd-chain-sdk

> 🦞 CLAWD Chain is entering its mainnet-first era.
> The mission: ship a production-ready Layer 1 with verifiable execution, secure consensus, and a progressive path toward post-quantum authorization.
> Mainnet first. Quantum resilience next.
> Built with Lean. Powered by $CLAWD.

See the [roadmap](docs/ROADMAP.md).

Rust SDK for **Clawd Chain**: Anza's [Solana SDK](https://github.com/anza-xyz/solana-sdk)
(fork of `916c242f`, all upstream crates unmodified) plus Clawd Chain crates
for cluster constants, a post-quantum key registry, post-quantum signatures,
and the Solana Privacy Rings indexer API.

> **Status: experimental.** The post-quantum crates are unaudited and nothing
> on the live chain verifies PQ signatures yet. A PQ key registry program
> **is** live on Clawd Chain (see
> [docs/POST-QUANTUM-PLAN.md](docs/POST-QUANTUM-PLAN.md) §5a); it stores
> commitments only and does not verify PQ signatures. The same Clawd-format
> registry is also on Solana mainnet at
> `E47J9WGgbnTUE4fi5s9kfeq3cpgCGXV273itGNEA6weW`, with a byte-for-byte build
> reproduction in
> [docs/evidence/pq-registry-mainnet-reproduction.md](docs/evidence/pq-registry-mainnet-reproduction.md);
> it is upgradeable, unaudited and likewise verifies no PQ signatures. Clawd
> Chain itself is a single-validator test network. Don't protect funds with
> these keys.

## Clawd Chain at a glance

| | |
|---|---|
| Validator | Agave 4.3.2 + Alpenglow (`getVersion`: solana-core 4.3.2, feature-set 3383571666) |
| Genesis hash | `BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP` |
| Shred version | 1106 |
| Native token | CLAWD, 9 decimals |
| RPC | https://rpc.clawdchain.trade |
| Explorer | https://explorer.clawdchain.trade/explorer |
| Faucet | https://faucet.clawdchain.trade (6,942 CLAWD per wallet per 12 h, 13,884 CLAWD per IP per 12 h; 20-bit PoW `GET /challenge`, `POST /airdrop`) |
| API / MCP | https://api.clawdchain.trade · https://mcp.clawdchain.trade/mcp |
| Gossip entrypoint | `95.216.154.157:8000` |
| Bootstrap validator | identity `G8n4ULCi7maxGKK6PR5QJ3MzTbhWwPRf4J4cAZkg2HHR`, vote `6J5BtS3wGG4jsEwDLoKW9AghcT4fty1PfqNMVcMaQVBA` |

Values were observed on 2026-12-04. Transaction v1 (SIMD-0385, 4,096-byte
transactions) and Alpenglow are active from slot 0 (feature accounts read
from the public RPC on 2026-12-04).

## Clawd Chain crates

| crate | what it is | status |
|---|---|---|
| [`clawd-chain-cluster`](clawd-chain-cluster) | genesis, shred version, feature set, endpoints, validator keys, faucet constants, exact CLAWD ⇄ lamport formatting/parsing | stable data, no network |
| [`clawd-pq-bandwidth`](clawd-pq-bandwidth) | reproducible shred and bandwidth model for PQ signatures and Bunker Mode, with cited Agave shred sizes; prints the tables in `docs/PQ-BANDWIDTH.md` | **research** |
| [`clawd-pq-key-registry-interface`](clawd-pq-key-registry-interface) | PQ key registry wire format: scheme ids, SHA-256 Merkle commitment bound to the Ed25519 authority, inclusion proofs, `Register`/`Replace`/`Remove` instructions, 120-byte record, PDA, reference processor | **experimental**; program id `ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD` |
| [`clawd-pq-key-registry-program`](clawd-pq-key-registry-program) | the registry as an ordinary upgradeable SBF program (no validator fork); stores commitments only, does **not** verify PQ signatures | **live on Clawd Chain**, experimental, unaudited; see `docs/POST-QUANTUM-PLAN.md` §5a |
| [`clawd-pq-registry-v1-compat`](clawd-pq-registry-v1-compat) | client for the official [Solana PQ Key Registry v1](https://github.com/solana-program/pq-key-registry) format: all 11 scheme IDs, height-5 tree, roots, proofs, key files, update lock, PDA, 114-byte account, `Create`/`Update`/`Close`; passes all official KATs, byte-exact with the official crates | **experimental**; own workspace |
| [`clawd-pq-registry-v1-program`](clawd-pq-registry-v1-program) | v1 on-chain program adapted from the official Apache-2.0 program: spec instructions, account, PDA, error codes 0-9, prefund `Create`, update lock, NotTopLevel checks; 22 Mollusk tests, 10,160-byte SBF build | **experimental, unaudited, not deployed**; placeholder program id |
| [`clawd-pq-signatures`](clawd-pq-signatures) | `PqSigner` trait, `verify()`, HKDF-SHA512 key derivation from an existing Ed25519 seed; SLH-DSA (default), Falcon-512 (`falcon`), ML-DSA-44 (`ml-dsa`); `bunker` envelope with registry key references | **experimental, unaudited** |
| [`clawd-privacy-rings`](clawd-privacy-rings) | typed models + blocking client (`http` feature) for the Helius Solana Privacy Rings indexer (7 methods), configurable base URL | works against Helius mainnet; no Clawd Chain indexer exists yet |

### Clawd Chain Anchor layer

[`anchor/`](anchor) is an Anchor 1.2 layer for writing Clawd Chain programs:
`clawd-anchor-lang` (PQ-signer account constraints backed by the PQ key
registry, registry CPI builders, cluster constants), the `clawd-anchor` CLI
(`init`, `cluster`, `verify-rpc`, `pq-record`), an example program with
LiteSVM tests, and the `@clawd-chain/anchor` TypeScript client. Experimental,
not deployed; see [anchor/README.md](anchor/README.md).

Shared byte-exact test vectors for other implementations (the Lean client)
are in [`vectors/`](vectors), with an independent stdlib-only Python checker
in `scripts/clawd/check_vectors.py`.

## Build and test

```sh
# The workspace's file-download crate links OpenSSL. Without pkg-config:
export OPENSSL_LIB_DIR=/usr/lib/x86_64-linux-gnu OPENSSL_INCLUDE_DIR=/usr/include

cargo check --workspace
cargo test -p clawd-chain-cluster -p clawd-pq-key-registry-interface -p clawd-pq-key-registry-program
cargo test -p clawd-pq-signatures --features all-schemes
cargo test -p clawd-pq-bandwidth
cargo test -p clawd-privacy-rings --features http
python3 scripts/clawd/check_vectors.py

# Everything, including the registry program's LiteSVM tests (they run
# cargo-build-sbf first if target/deploy/*.so is missing; rebuild after edits)
cargo test --workspace

# Lean 4 model (formal/) and its conformance with the Rust code and vectors
(cd formal && lake build)
CLAWD_REQUIRE_LEAN=1 cargo test -p clawd-pq-key-registry-interface --test lean_conformance

# Optional live Privacy Rings test (3 reads = 30 Helius credits):
HELIUS_API_KEY=... cargo test -p clawd-privacy-rings --features http --test live -- --ignored
```

The toolchain is pinned by `rust-toolchain.toml` (Rust 1.97.1; upstream used 1.93.0). The
workspace MSRV (`rust-version`) stays 1.89.0 because on-chain crates must still build with
Solana platform-tools (`cargo-build-sbf`, rustc 1.95-sbpf).

## Example

```rust
use clawd_chain_cluster::{format_clawd_with_symbol, parse_clawd, ENDPOINTS, GENESIS_HASH};
use clawd_pq_signatures::{PqKeypair, PqSigner, SchemeId, verify};
use clawd_pq_key_registry_interface::{authority_commitment, instruction};

let lamports = parse_clawd("68.55")?;                  // 68_550_000_000
println!("{}", format_clawd_with_symbol(lamports));     // "68.55 CLAWD"

// Derive a hash-based PQ key from the wallet's existing 32-byte Ed25519 seed.
let kp = PqKeypair::derive(&ed25519_seed, SchemeId::SLH_DSA_SHA2_128S, 0)?;
let sig = kp.sign(b"hello")?;
verify(kp.scheme(), &kp.public_key(), b"hello", &sig)?;

// Commit to it and build the Register instruction for the registry
// program (live on Clawd Chain; see docs/POST-QUANTUM-PLAN.md §5a).
let commitment = authority_commitment(&authority.to_bytes(), &[kp.registry_key()])?;
let ix = instruction::register(&authority, commitment, vec![kp.scheme()])?;
```

## Docs

- [docs/ROADMAP.md](docs/ROADMAP.md): mainnet-first roadmap, phases and exit criteria
- [docs/POST-QUANTUM-PLAN.md](docs/POST-QUANTUM-PLAN.md): Anza's phases mapped to Clawd Chain
- [docs/PQ-KEY-REGISTRY-INTEGRATION.md](docs/PQ-KEY-REGISTRY-INTEGRATION.md): integrating the PQ key registry — accounts, instructions, PDA, commitment, end-to-end wallet/verifier flow, deployment status
- [docs/PQ-BANDWIDTH.md](docs/PQ-BANDWIDTH.md): PQ signature sizes vs. shreds and bandwidth, and how Bunker Mode reduces the extra bytes (research)
- [docs/BUNKER-MODE.md](docs/BUNKER-MODE.md): Bunker Mode cold-storage prototype and Bunkr multisig app, how they relate to the registry, trust boundary
- [docs/PRIVACY-RINGS.md](docs/PRIVACY-RINGS.md): using Privacy Rings now, and what native support would take
- [vectors/README.md](vectors/README.md): vector formats for the Lean client
- [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md): the upstream Solana SDK README

## License

Apache-2.0, as upstream. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
