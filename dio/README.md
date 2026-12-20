# dio/ — the Clawd Chain SDK in Dionysus (first slice)

This package starts the Dionysus implementation of the SDK: chain and
policy types plus the EdgeNet TxV2 transaction-policy flow from
[docs/EDGENET-TXV2-INTEROP.md](../docs/EDGENET-TXV2-INTEROP.md), written
in Dionysus (`.dio`) and compiled with the Dionysus compiler. It is
additive — nothing in the Rust workspace changes.

## What exists

| File | Contents |
| --- | --- |
| `src/txv2_policy.dio` | The `edgenet_txv2` fixture policy (P0 grammar) plus TxV2 policy functions: `txv2_max_payload` (8,192-byte client limit), `payload_within_limit`, `classify_cluster` / `cluster_known` / `is_edgenet` (EdgeNet and Clawd Chain genesis hashes), `validate_tx_policy` |
| `src/chains.dio` | Vendored copy of the Dionysus stdlib chain interface (byte-identical to upstream; the test suite hash-checks it) |
| `src/amounts.dio` | Vendored stdlib checked arithmetic |
| `src/policy.dio` | Vendored stdlib policy constructs |
| `build.py` | Compiles every `src/*.dio` to Python + IR-JSON under `build/`, then runs the tests |
| `tests/test_dio.py` | Interpreter-vs-compiled differential tests, a receipt differential against Dionysus `core.py`, and the vendoring hash check |

## Boundaries

- **Builders/validators only.** No signer, no RPC, no transaction
  construction, no network. `validate_tx_policy` accepts only the
  offline modes (`offline`, `fixture`); `live` and every unrecognized
  mode fail closed. Per the interop doc, this work makes no
  transaction-signer change to the Rust SDK, and a local limit check
  is not a network acceptance result.
- Other chains are interface-only, exactly as in Dionysus's INTEROP
  discipline: the vendored `chains.dio` profiles validate fixture
  shape for Bitcoin/Ethereum/Zcash and execute nothing.
- PQ signatures are not verified by anything here; the TxV2 doc's
  ML-DSA-44 verification lives in the client projects it links.

## Build and test

Requires a checkout of the Dionysus repository
(github.com/Solizardking/Dionysus) with its compiler. Its location is
`$DIONYSUS_HOME`, defaulting to a sibling checkout named
`dionysus-lang`. Nothing is installed; Python 3.10+ only.

```
python3 dio/build.py            # compile all sources + run tests
python3 dio/build.py --no-test  # compile only
```

## What's next

- Grow the TxV2 slice from policy validation toward transaction
  *building* (unsigned, offline) once the Dionysus function layer has
  byte/string handling.
- Replace the vendored stdlib copies with a real Dionysus import
  mechanism when the compiler grows one.
- A Rust-side binding that consumes the IR-JSON the compiler emits,
  so the same policy can be checked by both implementations.
