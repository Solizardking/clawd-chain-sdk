# Clawd PQ Key Registry: exact mainnet build reproduction

**Result: byte-for-byte match in Linux CI.** On December 11, 2026 at 03:32 UTC, the GitHub Actions runner rebuilt the pinned source and compared it with the executable pulled via finalized Solana mainnet RPC. Both files were 77,896 bytes and had the same raw SHA-256:

```text
b8630c65d17731e4bb15538622cb9f4341b1db394600738be261fdc92c58518c
```

| Field | Value |
| --- | --- |
| Program | [E47J9WGgbnTUE4fi5s9kfeq3cpgCGXV273itGNEA6weW](https://solscan.io/account/E47J9WGgbnTUE4fi5s9kfeq3cpgCGXV273itGNEA6weW) |
| ProgramData | `6t1r877ecxBE1aTwUoprFFiRDMNiqdkztDESeYigpiZT` |
| Deployment slot / RPC observation slot | 479201716 / 480052387 |
| Historical source | [331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5](https://github.com/Solizardking/clawd-chain-sdk/tree/331d7abcd7bf9e1d4a69c72bf61da0ef373bb1d5) |
| Cargo.lock SHA-256 | `a07d14ccf86227322553d909a2bc6e687444c760de21c051bb1c2afe4f690cc9` |
| Build image | `solanafoundation/solana-verifiable-build@sha256:16053d845922e798ab1852d3fe222faf5a23eeb1db3a13d30b70d6b6e82184ae` |
| Build settings | Linux AMD64, sBPF v3, platform tools v1.54, dependencies locked |

- [Successful workflow and logs](https://github.com/Solizardking/clawd-chain-sdk/actions/runs/48706219776)
- [Download the two binaries and machine-readable CI receipt](https://github.com/Solizardking/clawd-chain-sdk/actions/runs/48706219776/artifacts/16483214584) (GitHub artifact retention applies)
- [Earlier operator observation](pq-registry-mainnet.json)
- [Pinned reproduction and model-audit workflow](../../.github/workflows/pq-registry-evidence.yml)

This establishes build-to-deployment byte equality at the observed slot. The same workflow checked the Lean registry model in a separate job; that does not prove that the model and deployed executable behave identically. This receipt is not an OtterSec attestation or a third-party security audit. The program remains upgradeable and stores PQ public-key commitments only; it does not verify PQ signatures on-chain. No registry transaction, upgrade, or on-chain attestation was submitted to publish this receipt.
