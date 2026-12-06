[toolchain]
anchor_version = "1.2.2"

[features]
resolution = true
skip-lint = false

[programs.localnet]
{{snake}} = "{{program_id}}"


# Clawd Chain (Agave 4.3.2 + Alpenglow, genesis BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP)
# is not an Anchor cluster name; pass its RPC URL. Deploy only after review:
#   anchor deploy --provider.cluster https://rpc.clawdchain.trade
[provider]
cluster = "localnet"
wallet = "~/.config/solana/id.json"

[scripts]
test = "cargo test"
