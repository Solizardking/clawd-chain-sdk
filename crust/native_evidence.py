"""Read-only exact Crust canary evidence, without RPC or signer access."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ELF_SHA256 = "584fc5e5b9f58f9c58af1e13a44e0c3601194346b172a7ac8377ceb351fcd147"
PROOF_SHA256 = "fdc924e8bd54fc1c4e55ec45eb0a534fe11dc20b84596cc63fe708d21896fe76"
PROOF_COMMIT = "29d5611db9ec2880a875b409682657b6ce8c6e3e"
SCHEMA = "clawd-sdk/crust-canary-evidence/v1"


def inspect_canary(elf, *, crust_home=None, lean=None, replay_proof=False):
    """Return evidence for this artifact; raise on mismatch or failed replay."""
    with Path(elf).open("rb") as handle:
        data = handle.read(233)
    if len(data) != 232 or hashlib.sha256(data).hexdigest() != ELF_SHA256:
        raise ValueError("ELF does not match the pinned 232-byte Crust canary")
    result = {
        "schema": SCHEMA,
        "elf": {"bytes": len(data), "sha256": ELF_SHA256, "identity": "matched"},
        "proof": {"status": "not_run", "source_commit": PROOF_COMMIT,
                  "scope": "reference instruction model, no accounts, 24-byte input"},
        "runtime": {"status": "not_run"},
        "network": "none",
    }
    if not replay_proof:
        return result
    if crust_home is None:
        raise ValueError("--crust-home is required to replay the proof")
    selected = lean or os.environ.get("CRUST_LEAN") or shutil.which("lean")
    if not selected:
        raise ValueError("Lean 4.36.0 is required for proof replay")
    executable = shutil.which(str(selected))
    if not executable:
        raise ValueError("Lean executable not found")
    executable = str(Path(executable).absolute())
    version = subprocess.check_output([executable, "--version"], timeout=10,
                                      text=True, encoding="utf-8")
    if not re.search(r"\bversion 4\.36\.0(?:,|\s|$)", version):
        raise ValueError("proof replay requires Lean 4.36.0")
    with (Path(crust_home) / "native" / "ExactCanary.lean").open("rb") as f:
        proof = f.read(65537)
    if len(proof) > 65536 or hashlib.sha256(proof).hexdigest() != PROOF_SHA256:
        raise ValueError("proof source does not match the reviewed pin")
    with tempfile.TemporaryDirectory(prefix="crust-sdk-proof-") as folder:
        root = Path(folder)
        (root / "ExactCanary.lean").write_bytes(proof)
        (root / "checked-debit.so").write_bytes(data)
        env = dict(os.environ)
        for key in ("LEAN_PATH", "LEAN_SRC_PATH"):
            env.pop(key, None)
        done = subprocess.run([executable, "--run", "ExactCanary.lean", "checked-debit.so"],
                              cwd=root, env=env, timeout=180, capture_output=True,
                              text=True, encoding="utf-8")
    if (done.returncode or "sorryAx" in done.stdout + done.stderr
        or "Exact ELF matched; scoped instruction theorem checked." not in done.stdout.splitlines()):
        raise ValueError("Lean proof replay failed: " + (done.stderr or done.stdout).strip())
    result["proof"].update(status="kernel_replayed", lean="4.36.0",
                           source_sha256=PROOF_SHA256, axioms=["propext", "Quot.sound"])
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("elf")
    parser.add_argument("--crust-home")
    parser.add_argument("--lean")
    parser.add_argument("--replay-proof", action="store_true")
    args = parser.parse_args()
    try:
        result = inspect_canary(args.elf, crust_home=args.crust_home, lean=args.lean,
                                replay_proof=args.replay_proof)
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        parser.exit(2, f"Crust evidence: {exc}\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
