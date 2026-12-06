# Clawd Chain Anchor layer (experimental)

Write on-chain programs for **Clawd Chain** (Agave 4.3.2 + Alpenglow, genesis
`BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP`, RPC `https://rpc.clawdchain.trade`)
with ordinary [Anchor](https://github.com/solana-foundation/anchor) 1.2, plus
first-class post-quantum (PQ) signer constraints backed by the live Clawd Chain
PQ key registry (`ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD`). It is one of
the first Anchor toolkits with PQ-key-aware account constraints.

> **Status: experimental, unaudited, not deployed.** The registry stores
> commitments to PQ public keys; **no PQ signature is verified on chain**. A
> PQ-signer constraint proves that the Ed25519 signer has a registry record
> committing to keys of the required scheme(s), and optionally that one
> concrete key is in that commitment (Merkle inclusion proof). Don't protect
> funds with it yet.

| path | what it is |
|---|---|
| [`clawd-anchor-lang`](clawd-anchor-lang) | Rust crate on top of `anchor-lang` 1.2: `PqKeyRecord` account type, `PqSigner` composite accounts, `require_pq_signer` / `require_scheme`, on-chain inclusion-proof check, registry CPI instruction builders, Clawd cluster constants, optional Privacy Rings client re-export |
| [`clawd-anchor-cli`](clawd-anchor-cli) | `clawd-anchor` binary: `init`, `cluster`, `verify-rpc`, `pq-record [--fetch]` (read-only; never signs or sends) |
| [`programs/pq-gated-vault`](programs/pq-gated-vault) | example program + LiteSVM tests against the real registry SBF binary; IDL in `idl/` |
| [`ts`](ts) | `@clawd-chain/anchor`: cluster config, genesis check, Anchor provider, PQ record PDA/decode/fetch |

This is a separate Cargo workspace from the SDK root (which is excluded via
`exclude = ["anchor"]`): Anchor and LiteSVM use the crates.io Solana crates,
while the SDK root builds the forked SDK crates from path. `clawd-anchor-lang`
depends on the SDK's `clawd-chain-cluster` and `clawd-pq-key-registry-interface`
by path, so the wire format is the one pinned by `vectors/`.

## Using it in a program

```toml
[dependencies]
anchor-lang = "1.2.2"
clawd-anchor-lang = { git = "https://github.com/Solizardking/clawd-chain-sdk" }

[features]
idl-build = ["anchor-lang/idl-build", "clawd-anchor-lang/idl-build"]
```

```rust
use {anchor_lang::prelude::*, clawd_anchor_lang::prelude::*};

#[derive(Accounts)]
pub struct Guarded<'info> {
    // Signer + its registry record: owner, PDA address and authority checked.
    pub pq: PqSigner<'info>,
}
// in the handler: ctx.accounts.pq.require_scheme(SchemeId::FN_DSA_512)?;

// Or spelled out, with the scheme requirement as a constraint:
#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        seeds = [PQ_RECORD_SEED, owner.key().as_ref()], bump,
        seeds::program = PQ_REGISTRY_ID,
        constraint = pq_record.authority == owner.key() @ ClawdAnchorError::PqAuthorityMismatch,
        constraint = pq_record.has_scheme(SchemeId::FN_DSA_512) @ ClawdAnchorError::PqSchemeNotRegistered,
    )]
    pub pq_record: Account<'info, PqKeyRecord>,
}
```

API summary (`clawd_anchor_lang`):

* `pq::PqKeyRecord`: read-only `Account<'info, PqKeyRecord>`; owner = registry,
  discriminator `CLWDPQKR`, fields `authority`, `commitment`, `schemes`,
  `deposit_lamports`, `registered_slot`, `updated_slot`; methods `has_scheme`,
  `has_all_schemes`, `verify_key(scheme, key, proof)`, `decode`.
* `pq::PqSigner<'info>`: composite `{ authority: Signer, record: Account<PqKeyRecord> }`
  with seeds/program/authority constraints; `require_scheme`.
* `pq::require_pq_signer(signer, record, Option<SchemeId>)`: the same check
  on raw `AccountInfo`s (e.g. `remaining_accounts`).
* `pq::instruction::{register, replace, remove}`: registry instructions for CPI
  (`invoke`) or clients, with Anchor types.
* `pq::{PQ_REGISTRY_ID, PQ_RECORD_SEED, pq_record_address, PqKeyRegistry, SchemeId, MAX_KEYS}`.
* `cluster::*`: genesis hash, shred version, feature set, endpoints, `RPC_URL`,
  CLAWD units/formatting (from `clawd-chain-cluster`).
* `error::ClawdAnchorError` (codes 7700+, so they don't collide with your
  program's 6000+ errors). These codes are not in your program's IDL.
* `privacy_rings` (feature `privacy-rings`, off-chain only): the Solana Privacy
  Rings indexer client. It is an off-chain JSON-RPC API, so there is no on-chain
  hook; no Clawd Chain indexer exists yet.

## CLI

```sh
cargo install --path anchor/clawd-anchor-cli     # or cargo run -p clawd-anchor-cli --
clawd-anchor init my-app [--sdk-path /path/to/clawd-chain-sdk]
clawd-anchor cluster
clawd-anchor verify-rpc                     # getGenesisHash + getVersion on rpc.clawdchain.trade
clawd-anchor pq-record <authority> --fetch  # derive + decode a registry record
```

## TypeScript

```js
import { Program } from '@anchor-lang/core';
import { clawdProvider, fetchPqRecord, PQ_SCHEMES } from '@clawd-chain/anchor';
import idl from './pq_gated_vault.json' with { type: 'json' };

const provider = await clawdProvider(wallet);           // checks the genesis hash
const program = new Program(idl, provider);
await program.methods.withdraw(new BN(1e9)).accounts({ owner: wallet.publicKey }).rpc();
const rec = await fetchPqRecord(provider.connection, wallet.publicKey);
```

Anchor TS resolves the registry record PDA from the IDL (seeds + registry
program). Anchor TS does not resolve seeds that reference a field inside a
composite (`pq.authority`), so pass such accounts explicitly.

## Build and test

Needs the Agave/Solana CLI (cargo-build-sbf; tested with 4.3.2, platform-tools
v1.52) and Rust 1.97.1 (repo `rust-toolchain.toml`).

```sh
export OPENSSL_LIB_DIR=/usr/lib/x86_64-linux-gnu OPENSSL_INCLUDE_DIR=/usr/include
cargo-build-sbf --manifest-path clawd-pq-key-registry-program/Cargo.toml   # -> target/deploy
cd anchor
cargo-build-sbf --manifest-path programs/pq-gated-vault/Cargo.toml          # -> anchor/target/deploy
cargo test                                   # lib + CLI unit tests, LiteSVM end-to-end
anchor idl build -p pq-gated-vault -o programs/pq-gated-vault/idl/pq_gated_vault.json
(cd ts && npm install && npm test)
```

The LiteSVM suite loads **both** SBF binaries (the real registry and the vault)
and checks: no record → rejected; Falcon + SLH-DSA record → withdraw works and
can't go below rent-exempt; SLH-DSA-only record → `PqSchemeNotRegistered`;
someone else's record → `ConstraintSeeds`; removed record → rejected again;
on-chain inclusion proof accepts the real key and rejects a forged one.

## Before deploying to Clawd Chain

Nothing in this directory is deployed. A deploy needs review first:

1. Generate the real program keypair, `anchor keys sync`, and rebuild
   (`He7LC8f5…` is a local test id; its keypair is not in the repo).
2. Run against `solana-test-validator --clone ArWFpGy… --url https://rpc.clawdchain.trade`
   (or `--bpf-program` with the built registry).
3. Security review of `clawd-anchor-lang` and the example (unaudited).
4. Fund a deployer with CLAWD and `anchor deploy --provider.cluster https://rpc.clawdchain.trade`
   only after sign-off.

## License

Apache-2.0. Built on Anchor (Apache-2.0, © Coral and the Anchor contributors),
used as unmodified dependencies; see [`../NOTICE`](../NOTICE).
