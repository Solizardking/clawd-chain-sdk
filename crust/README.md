# crust/ — the Clawd Chain SDK in Crust (first slice)

This package starts the Crust implementation of the SDK: chain and
policy types plus the EdgeNet TxV2 transaction-policy flow from
[docs/EDGENET-TXV2-INTEROP.md](../docs/EDGENET-TXV2-INTEROP.md), written
in Crust (`.crust`) and compiled with the Crust compiler. It is
additive — nothing in the Rust workspace changes.

## What exists

| File | Contents |
| --- | --- |
| `src/txv2_policy.crust` | The `edgenet_txv2` fixture policy (P0 grammar) plus TxV2 policy functions: `txv2_max_payload` (8,192-byte client limit), `payload_within_limit`, `classify_cluster` / `cluster_known` / `is_edgenet` (EdgeNet and Clawd Chain genesis hashes), `validate_tx_policy` |
| `src/chains.crust` | Vendored copy of the Crust stdlib chain interface (byte-identical to upstream; the test suite hash-checks it) |
| `src/amounts.crust` | Vendored stdlib checked arithmetic |
| `src/policy.crust` | Vendored stdlib policy constructs |
| `build.py` | Compiles every `src/*.crust` to Python + IR-JSON under `build/`, then runs the tests |
| `tests/test_dio.py` | Interpreter-vs-compiled differential tests, a receipt differential against Crust `core.py`, and the vendoring hash check |
| `client.py` | SDK client for the Crust toolchain (compiler + prover + verifier): `compile_spec`, `prove_spec`, `read_receipt`, `verify_receipt` over the toolchain's `crust` CLI in `$CRUST_HOME` |
| `examples/solana_transfer.crust` | Vendored Crust chain spec (from the Crust repo's `chains/examples/`): a Solana program-owned transfer with five model-level obligations |
| `tests/test_client.py` | End-to-end client tests: compile + prove + verify the Solana example locally (skipped without a Crust checkout / Lean toolchain) |

## Toolchain client

`crust/client.py` wraps the Crust toolchain so SDK consumers can
formally verify a program *spec* — for Solana, Bitcoin, Ethereum or
Zcash — in the one Crust language: compile the spec to a per-chain
verification package (Lean model module + `crust/obligations/v1`
manifest), prove the obligations, and read/verify the resulting
`crust/verification-receipt/v1` receipt. Fidelity is **model-level**:
a proved obligation is a kernel-checked statement about the chain's
Lean execution model in the Crust repository, never about deployed
bytecode. See the Crust repo's `docs/crust-toolchain.md`.

## Boundaries

- **Builders/validators only.** No signer, no RPC, no transaction
  construction, no network. `validate_tx_policy` accepts only the
  offline modes (`offline`, `fixture`); `live` and every unrecognized
  mode fail closed. Per the interop doc, this work makes no
  transaction-signer change to the Rust SDK, and a local limit check
  is not a network acceptance result.
- Other chains are interface-only, exactly as in Crust's INTEROP
  discipline: the vendored `chains.crust` profiles validate fixture
  shape for Bitcoin/Ethereum/Zcash and execute nothing.
- PQ signatures are not verified by anything here; the TxV2 doc's
  ML-DSA-44 verification lives in the client projects it links.

## Build and test

Requires a checkout of the Crust repository
(github.com/Solizardking/Crust) with its compiler. Its location is
`$CRUST_HOME`, defaulting to a sibling checkout named
`crust-lang`. Nothing is installed; Python 3.10+ only.

```
python3 crust/build.py            # compile all sources + run tests
python3 crust/build.py --no-test  # compile only
```

## What's next

- Grow the TxV2 slice from policy validation toward transaction
  *building* (unsigned, offline) once the Crust function layer has
  byte/string handling.
- Replace the vendored stdlib copies with a real Crust import
  mechanism when the compiler grows one.
- A Rust-side binding that consumes the IR-JSON the compiler emits,
  so the same policy can be checked by both implementations.

## Inspect the exact native canary

From this SDK repository root:

```sh
python3 -m crust.native_evidence /path/to/checked-debit.so
python3 -m crust.native_evidence /path/to/checked-debit.so --crust-home /path/to/Crust --replay-proof
```

Identity mode matches the 232-byte reference image, but does not run a proof.
Replay mode requires Lean 4.36.0 and the exact pinned proof source from Crust
commit `29d5611db9ec2880a875b409682657b6ce8c6e3e`. It checks the source pin
before running Lean on a local snapshot of the input artifact. The evidence
reports the instruction theorem separately from runtime replay, which this
SDK command does not run. No transactions, RPC requests or user keys are used.
