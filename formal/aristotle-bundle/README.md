# Aristotle bundle: PQ key registry (prepared, NOT submitted)

Nothing in this folder has been uploaded. Uploading sends source code to
Harmonic (a third party) and a run spends credits; both need the owner's
explicit go for this project.

| file | what |
|---|---|
| `make-bundle.sh` | rebuilds `staged/` from an explicit file list, generates its Cargo.lock, packs the tarball, writes `FILELIST.txt` and `SHA256SUMS` |
| `staged/` | the upload (git-ignored; recreate with `./make-bundle.sh`) |
| `clawd-pq-registry-aristotle.tar.gz` | packed `staged/` (sha256 `2548021c2dfa8b7a085c443458e9b7d57f0460c1a1b22a293c883dac98787213`) |
| `PROMPT.md` | the goal text sent with the run |
| `FILELIST.txt`, `SHA256SUMS` | the 27 staged files and their hashes |
| `DRY-RUN.txt` | `aristotle submit --dry-run` output: 27 files, 34.7 KB, matches `FILELIST.txt` |
| `RECORD.md` | run record (empty until a run happens) |

## Contents

The two Rust crates (`clawd-pq-key-registry-program`, `clawd-pq-key-registry-interface`,
sources only, no tests) in a standalone Cargo workspace that takes the Solana
SDK crates from crates.io at the same versions as this repo; the property spec
(`SPEC.md`, properties P1-P12); `docs/FORMAL-VERIFICATION.md`; and the Lean 4
model as `reference-lean-model/`. The staged workspace builds and its unit
tests pass (`cargo test`: 8 passed).

Secret scan of names and contents (keypair, secret, .env, id_rsa, .pem,
deploy, mnemonic, credentials, PRIVATE KEY, api_key, token, 64-byte arrays):
no hits.

## What a verdict would and would not cover

* Aristotle verifies the **Rust source** and writes its own Lean. Its docs say
  a Lean-only project verifies nothing, so it will not fill the `sorry`s in
  `formal/`; those stay for us (or a Lean prover) to close.
* A verdict covers Harmonic's compiler semantics for the staged sources, **not
  the deployed bytes**. The staged workspace builds a different `.so`
  (sha256 `219ec526…`, crates.io dependency sources) from the deployed one
  (`fb2c8779…`, rebuilt byte-identically from this repo). Binding a verdict to
  the on-chain program would need the full SDK workspace uploaded instead.
* The system program (CPI callee), sysvars and PDA off-curve property are
  assumptions (SPEC.md "External contracts").

## Planned submission (do not run without the owner's go)

CLI (from this folder, after `./make-bundle.sh` and `aristotle login` by the owner):

```sh
aristotle balance
aristotle submit --prompt-file PROMPT.md --project-dir staged --include-ignored \
  --name clawd-pq-key-registry
aristotle balance
```

`--include-ignored` is needed because `staged/` is git-ignored in this repo.
Questions stay enabled; any question goes to the owner verbatim.

MCP alternative (connector `user-harmonic-aristotle`): `get_credit_balance`;
`create_upload {platform: "linux"}` then PUT the tarball to the returned link;
`start_run {prompt: <PROMPT.md>, upload_id, name: "clawd-pq-key-registry"}`
(first call returns a confirmation for the owner; only with their yes, call again
with `confirmed: true` and the `confirmation_id`).
