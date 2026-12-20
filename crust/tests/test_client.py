"""Tests for the SDK Crust toolchain client (crust/client.py).

End-to-end and local: compile the vendored Solana example spec into
a verification package, prove it with the toolchain's local Lean
kernel, and re-verify the receipt. Skipped (not failed) when no
Crust checkout or no Lean toolchain is available, mirroring the
vendoring hash-check convention in test_crust.py.

The example spec is vendored from the Crust repository
(chains/examples/solana_transfer.crust); its obligations are
model-level statements about the Crust.Solana Lean model, not about
any deployed program.
"""
import os
import sys
import tempfile
import unittest
from pathlib import Path

CRUST_DIR = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(CRUST_DIR))

import client  # noqa: E402

EXAMPLE = CRUST_DIR / "examples" / "solana_transfer.crust"
HOME = client.crust_home()
HAVE_TOOLCHAIN = client.toolchain_available(HOME)
HAVE_LEAN = (HOME / ".elan").exists() or os.environ.get("CRUST_LEAN") \
    or (Path.home() / ".elan" / "bin" / "lean").is_file()


@unittest.skipUnless(HAVE_TOOLCHAIN, "Crust toolchain checkout unavailable")
class ClientCompileTests(unittest.TestCase):
    def test_compile_solana_example(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, manifest, err = client.compile_spec(
                EXAMPLE, "solana", tmp, home=HOME)
            self.assertEqual(code, 0, err)
            self.assertEqual(manifest["schema"], "crust/obligations/v1")
            self.assertEqual(manifest["chain"], "solana")
            self.assertEqual(manifest["fidelity"], "model-level")
            self.assertEqual(len(manifest["obligations"]), 5)
            self.assertTrue(
                (Path(tmp) / "solana_transfer.lean").is_file())

    def test_compile_wrong_chain_is_invalid(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, manifest, _ = client.compile_spec(
                EXAMPLE, "bitcoin", tmp, home=HOME)
            self.assertEqual(code, client.INVALID)
            self.assertIsNone(manifest)


@unittest.skipUnless(HAVE_TOOLCHAIN and HAVE_LEAN,
                     "Crust toolchain or Lean unavailable")
class ClientProveTests(unittest.TestCase):
    def test_prove_and_verify_solana_example(self):
        with tempfile.TemporaryDirectory() as tmp:
            receipt_path = Path(tmp) / "solana.receipt.json"
            code, receipt, out = client.prove_spec(
                EXAMPLE, receipt_path, home=HOME)
            self.assertEqual(code, 0, out)
            self.assertEqual(receipt["schema"],
                             "crust/verification-receipt/v1")
            self.assertEqual(receipt["kind"], "toolchain")
            summary = client.receipt_summary(receipt)
            self.assertEqual(summary, {
                "chain": "solana", "spec": "solana_transfer",
                "fidelity": "model-level", "proved": 5, "total": 5,
                "verified": True})
            for record in receipt["obligations"]:
                self.assertEqual(record["status"], "proved")
                self.assertEqual(record["backend"], "lean-local")
            code, messages = client.verify_receipt(receipt_path, home=HOME)
            self.assertEqual(code, 0, messages)
            reread = client.read_receipt(receipt_path)
            self.assertEqual(reread["summary"], receipt["summary"])


if __name__ == "__main__":
    unittest.main()
