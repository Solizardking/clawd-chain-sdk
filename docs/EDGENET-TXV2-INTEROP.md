# EdgeNet TxV2 interop

Keep the temporary EdgeNet feature set separate from Clawd Chain and Solana defaults. RPC: https://edgenet.solana.com/. Genesis: `wnK3YuJPu95kQmNkCsSNZVphQBANPDxqXVrwBQndFWk`. Check live [cluster metadata](https://edgenet.solana.com/info.json) before an experiment. Cluster resets stop the experiment; no fallback. Test SOL only.

- [Bunkr parity harness](https://github.com/Solizardking/bunkr/pull/22): web3.js 4.0.0-experimental-20261218223435 + Kit 8.7.0-experimental-20261218140548, locked in a separate Node project. Round-trip Bunkr's 3,906-byte public fixture, web3 verifies ML-DSA-44, Kit checks the 8,192-byte client limit. Do not fund fixture keys.
- [Clawd Wallet](https://github.com/Solizardking/clawd-wallet/blob/main/docs/EDGENET.md) and [Agent Mail Android](https://github.com/Solizardking/agent-mail/tree/main/mobile): keep existing pinned network paths. Reuse the test fixture before any typed signing is enabled.
- Clawd Chain Rust SDK: no transaction signer change in this document. Pin the upstream typed-signature SDK revision before claiming Rust parity; do not reuse the key-registry intent signature as a native TxV2 signature.
- [Rattle port](https://github.com/Solizardking/Solana-clawd-rattle): offline arithmetic first; no Rattle validator or sBPF backend is claimed here.

A local 8,192-byte limit check is not a network acceptance result. A network simulation is not a finalized transfer. A finalized transfer does not identify its signing device.
