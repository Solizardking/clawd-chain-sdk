# {{kebab}}

A Clawd Chain Anchor program scaffolded by `clawd-anchor init`.

```sh
anchor build                # or: cargo-build-sbf --manifest-path programs/{{kebab}}/Cargo.toml
anchor keys sync            # writes your real program id into lib.rs and Anchor.toml
clawd-anchor verify-rpc     # checks https://rpc.clawdchain.trade is Clawd Chain
```

`guarded_bump` uses `PqSigner` from `clawd-anchor-lang`: the signer must have
a record in the Clawd Chain PQ key registry
(`ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD`) that commits to a Falcon key.
The registry stores commitments only; PQ signatures are not verified on chain.
