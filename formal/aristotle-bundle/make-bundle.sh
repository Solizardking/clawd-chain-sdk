#!/usr/bin/env bash
# Stages the Aristotle upload from an explicit file list and packs it.
# Sends nothing. Usage: formal/aristotle-bundle/make-bundle.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
st="$here/staged"
rm -rf "$st"
mkdir -p "$st"

# Hand-built file list (nothing else enters the bundle).
files=(
  clawd-pq-key-registry-interface/src/lib.rs
  clawd-pq-key-registry-interface/src/commitment.rs
  clawd-pq-key-registry-interface/src/error.rs
  clawd-pq-key-registry-interface/src/instruction.rs
  clawd-pq-key-registry-interface/src/processor.rs
  clawd-pq-key-registry-interface/src/scheme.rs
  clawd-pq-key-registry-interface/src/state.rs
  clawd-pq-key-registry-program/src/lib.rs
  clawd-pq-key-registry-program/src/processor.rs
  clawd-pq-key-registry-program/SPEC.md
  docs/FORMAL-VERIFICATION.md
  formal/lean-toolchain
  formal/lakefile.toml
  formal/PqRegistry.lean
  formal/PqRegistry/Bytes.lean
  formal/PqRegistry/Scheme.lean
  formal/PqRegistry/Record.lean
  formal/PqRegistry/Instruction.lean
  formal/PqRegistry/Commitment.lean
  formal/PqRegistry/Model.lean
  formal/PqRegistry/Theorems.lean
  formal/PqRegistry/Serialization.lean
)
for f in "${files[@]}"; do
  dst="$st/$f"
  case "$f" in formal/*) dst="$st/reference-lean-model/${f#formal/}";; esac
  mkdir -p "$(dirname "$dst")"
  cp "$root/$f" "$dst"
done
cp "$st/clawd-pq-key-registry-program/SPEC.md" "$st/SPEC.md"

# Standalone workspace: the SDK's path crates replaced by the same crates
# from crates.io, so the two registry crates build on their own.
cat > "$st/Cargo.toml" <<'TOML'
[workspace]
resolver = "2"
members = ["clawd-pq-key-registry-interface", "clawd-pq-key-registry-program"]

[workspace.package]
repository = "https://github.com/Solizardking/clawd-chain-sdk"
license = "Apache-2.0"
edition = "2021"

[workspace.dependencies]
sha2 = { version = "0.10.8", default-features = false }
solana-account-info = "3.2"
solana-address = "2.9"
solana-clock = "4"
solana-cpi = "3.1"
solana-instruction = { version = "4", default-features = false }
solana-msg = { version = "3.1", default-features = false }
solana-program-entrypoint = "3.1"
solana-program-error = "3.0.1"
solana-rent = { version = "4.5", default-features = false }
solana-sdk-ids = "3.1"
solana-system-interface = "3.3"
thiserror = { version = "2.0.18", default-features = false }

[workspace.lints.rust.unexpected_cfgs]
level = "warn"
check-cfg = ['cfg(target_os, values("solana"))']

# Same release profile as the SDK workspace the deployed binary came from.
[profile.release]
split-debuginfo = "unpacked"
lto = "thin"
TOML
cat > "$st/clawd-pq-key-registry-interface/Cargo.toml" <<'TOML'
[package]
name = "clawd-pq-key-registry-interface"
version = "0.1.0"
repository = { workspace = true }
license = { workspace = true }
edition = { workspace = true }
publish = false

[dependencies]
sha2 = { workspace = true }
solana-address = { workspace = true, features = ["curve25519", "decode", "std"] }
solana-instruction = { workspace = true, features = ["std"] }
solana-rent = { workspace = true }
solana-sdk-ids = { workspace = true }
thiserror = { workspace = true, features = ["std"] }

[lints]
workspace = true
TOML
sed -n '1,/^\[lints\]/p' "$root/clawd-pq-key-registry-program/Cargo.toml" \
  | sed '/^# Integration tests/,/^\[lints\]/{/^\[lints\]/!d}' \
  | sed 's/^solana-system-interface = .*/solana-system-interface = { workspace = true, features = ["bincode"] }/' \
  > "$st/clawd-pq-key-registry-program/Cargo.toml"
echo 'workspace = true' >> "$st/clawd-pq-key-registry-program/Cargo.toml"

cd "$st"
cargo generate-lockfile --quiet
find . -type f | sort > "$here/FILELIST.txt"
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-12-04 00:00Z' \
  -czf "$here/clawd-pq-registry-aristotle.tar.gz" -C "$st" .
(cd "$st" && find . -type f -print0 | sort -z | xargs -0 sha256sum) > "$here/SHA256SUMS"
sha256sum "$here/clawd-pq-registry-aristotle.tar.gz" | sed "s#$here/##" >> "$here/SHA256SUMS"
echo "staged $(wc -l < "$here/FILELIST.txt") files in $st"
