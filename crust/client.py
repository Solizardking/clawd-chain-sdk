"""SDK client for the Crust toolchain (compiler + prover + verifier).

Wraps the Crust repository's user-facing CLI (`python3 -m crustcli`)
so SDK consumers can compile a Crust chain spec into a verification
package, prove it, and read/verify the receipt — without importing
the toolchain's internals. The toolchain lives in the Crust
repository; its location is $CRUST_HOME (default: a sibling checkout
named "crust-lang", the same convention as build.py).

Everything is local and offline unless the operator configured the
toolchain's own fallbacks (prover v2 endpoint / Aristotle) in the
environment of the Crust checkout's process; this client sets none
of them and passes the environment through unchanged.

Receipts are `crust/verification-receipt/v1` documents of kind
"toolchain". Their fidelity is model-level: a proved obligation is a
statement about the chain's Lean execution model, never about
deployed bytecode. `verify_receipt` re-runs the toolchain's own
verifier (fresh compile, kernel re-check, evidence binding); a
receipt whose summary overclaims its obligations is rejected there.
"""
import json
import os
import subprocess
import sys
from pathlib import Path

CRUST_DIR = Path(__file__).resolve().parent

# Exit codes mirror the crust CLI: 0 ok, 2 invalid, 3 unverifiable.
OK, INVALID, UNVERIFIABLE = 0, 2, 3


def crust_home() -> Path:
    env = os.environ.get("CRUST_HOME")
    if env:
        return Path(env)
    return CRUST_DIR.parents[1] / "crust-lang"


def toolchain_available(home=None) -> bool:
    home = Path(home) if home else crust_home()
    return (home / "crustcli").is_dir() and (home / "compiler").is_dir()


def _run_cli(home, argv, timeout=600):
    if not toolchain_available(home):
        raise FileNotFoundError(
            f"Crust toolchain not found at {home} (set CRUST_HOME)")
    done = subprocess.run(
        [sys.executable, "-m", "crustcli", *argv],
        cwd=home, capture_output=True, text=True, timeout=timeout)
    return done.returncode, done.stdout, done.stderr


def compile_spec(spec_path, chain, out_dir, home=None):
    """Compile a chain spec into a verification package.

    Returns (exit_code, obligations_manifest_dict or None, stderr).
    The package in `out_dir` holds <spec>.lean (the Lean model
    module) and <spec>.obligations.json (crust/obligations/v1).
    """
    home = Path(home) if home else crust_home()
    code, _, err = _run_cli(home, ["compile", str(spec_path), "--chain",
                                   chain, "--out-dir", str(out_dir)])
    if code != 0:
        return code, None, err
    manifests = sorted(Path(out_dir).glob("*.obligations.json"))
    if len(manifests) != 1:
        return UNVERIFIABLE, None, "compile produced no obligations manifest"
    return OK, json.loads(manifests[0].read_text()), ""


def prove_spec(spec_path, receipt_path=None, home=None):
    """Compile and prove a chain spec with the Crust prover.

    Returns (exit_code, receipt_dict or None, stdout). Exit 0 only
    when every obligation proved; the receipt records the
    per-obligation truth either way.
    """
    home = Path(home) if home else crust_home()
    argv = ["prove", str(spec_path)]
    tmp_receipt = None
    if receipt_path is None:
        tmp_receipt = Path(spec_path).with_suffix(".receipt.json")
        receipt_path = tmp_receipt
    argv += ["--out", str(receipt_path)]
    code, out, _ = _run_cli(home, argv)
    if not Path(receipt_path).is_file():
        return (code or UNVERIFIABLE), None, out
    receipt = json.loads(Path(receipt_path).read_text())
    if tmp_receipt is not None:
        tmp_receipt.unlink()
    return code, receipt, out


def read_receipt(receipt_path):
    """Read a toolchain receipt JSON document."""
    return json.loads(Path(receipt_path).read_text())


def verify_receipt(receipt_path, home=None):
    """Re-check a toolchain receipt with the toolchain's verifier.

    Returns (exit_code, messages): 0 verified, 2 invalid/mismatched/
    overclaiming, 3 unverifiable (e.g. no Lean toolchain)."""
    home = Path(home) if home else crust_home()
    code, out, err = _run_cli(home, ["verify", str(receipt_path)])
    messages = [line for line in (out + err).splitlines() if line.strip()]
    return code, messages


def receipt_summary(receipt):
    """The honest one-line summary of a receipt: counts and fidelity,
    with 'verified' present only when the receipt itself claims it
    AND every obligation is proved."""
    summary = receipt["summary"]
    verified = summary["verified"] and \
        summary["proved"] == summary["total"]
    return {
        "chain": receipt["chain"],
        "spec": receipt["spec"],
        "fidelity": receipt["fidelity"],
        "proved": summary["proved"],
        "total": summary["total"],
        "verified": verified,
    }
