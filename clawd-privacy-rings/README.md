# clawd-privacy-rings

Types and a blocking client (`http` feature) for the Helius Solana Privacy
Rings indexer JSON-RPC API (OpenAPI 0.51.2): all seven documented methods,
error/pagination handling, configurable base URL (`Endpoint::custom`) for a
future Clawd Chain indexer. Helius indexes Solana mainnet/devnet only.

Live test (3 reads, 30 credits): `HELIUS_API_KEY=... cargo test --features http --test live -- --ignored`.
See `../docs/PRIVACY-RINGS.md`.
