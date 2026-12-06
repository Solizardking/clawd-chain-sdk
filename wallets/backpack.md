# Wallet integration — Backpack and other SVM wallets

Clawd Chain is an SVM chain: Solana tooling, addresses (Base58 Ed25519),
and transaction formats work as-is. Wallets identify the chain by its
**genesis hash** — there is no EIP-155 chain ID.

| | |
|---|---|
| Genesis hash | `BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP` |
| RPC (HTTP + WS on one domain) | https://rpc.clawdchain.trade · wss://rpc.clawdchain.trade |
| Native currency | Test CLAWD — 9 decimals (chain gas asset; **not** the Solana mainnet $CLAWD token) |
| Explorer | https://explorer.clawdchain.trade |
| Faucet | https://faucet.clawdchain.trade (6,942 CLAWD / wallet / 12 h, 20-bit PoW) |
| Environment | Public testnet — one validator, no bridge, assets have no value, state may be reset |

Machine-readable manifest: [`chain-metadata.json`](./chain-metadata.json)
(neutral format, not any single wallet's schema). Full listing package:
`docs/backpack-listing.md` in the clawd-chain repo.

## Connecting today (Backpack custom RPC)

Until a native listing lands, users connect through Backpack's documented
Solana custom-RPC setting: **Settings → Preferences → Solana → RPC
Connection → Custom** → `https://rpc.clawdchain.trade`. Until native
support, some screens may label the native balance **SOL** — display only;
the asset is test CLAWD. Never send real SOL or mainnet $CLAWD to a Clawd
Chain address expecting value: there is no bridge.

## Verify the chain before use

```js
import { Connection } from "@solana/web3.js";

const connection = new Connection("https://rpc.clawdchain.trade", "confirmed");
if ((await connection.getGenesisHash()) !==
    "BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP") {
  throw new Error("endpoint is not Clawd Chain");
}
```

The `clawd-chain-cluster` crate in this repo carries the same constants
(genesis, shred version, feature set, endpoints) for Rust integrators.

## The PQ key registry, for wallet developers

The registry program (`ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD`, live
on Clawd Chain) stores **commitments** to post-quantum keys — it does not
verify PQ signatures, and no wallet needs PQ signing support to use it:
Register / Replace / Remove are ordinary Ed25519-signed transactions built
by `clawd-pq-key-registry-interface` (see
`docs/PQ-KEY-REGISTRY-INTEGRATION.md`). PQ key derivation and signing live
in `clawd-pq-signatures` (SLH-DSA default, Falcon-512, ML-DSA-44;
experimental, unaudited). Programs deployed to this chain must be built
SBPF **v3+**.

## Status of the Backpack listing

A complete listing package has been prepared (endpoints, manifest,
program registry, engineering checklist, submission letter) and the
submission route is documented in it. **It has not been submitted to
Backpack yet, and no end-to-end Backpack test has been performed.** The
custom-RPC route above is the supported interim path.
