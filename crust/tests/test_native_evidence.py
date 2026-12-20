import os
from pathlib import Path
import tempfile
import unittest

from crust.native_evidence import inspect_canary


class NativeEvidenceTests(unittest.TestCase):
    def test_rejects_wrong_bytes_before_running_lean(self):
        with tempfile.TemporaryDirectory() as temp:
            p = Path(temp) / "wrong.so"
            p.write_bytes(b"\x00" * 232)
            with self.assertRaisesRegex(ValueError, "does not match"):
                inspect_canary(p, replay_proof=True)

    @unittest.skipUnless(os.getenv("CRUST_CANARY_ELF"), "set CRUST_CANARY_ELF")
    def test_real_canary(self):
        elf = Path(os.environ["CRUST_CANARY_ELF"])
        a = inspect_canary(elf)
        self.assertEqual(a["proof"]["status"], "not_run")
        self.assertEqual(a["runtime"]["status"], "not_run")
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "altered.so"
            raw = bytearray(elf.read_bytes())
            raw[120] ^= 1
            path.write_bytes(raw)
            with self.assertRaisesRegex(ValueError, "does not match"):
                inspect_canary(path)
        if os.getenv("CRUST_HOME"):
            checked = inspect_canary(elf, crust_home=os.environ["CRUST_HOME"], replay_proof=True)
            self.assertEqual(checked["proof"]["status"], "kernel_replayed")
            self.assertEqual(checked["runtime"]["status"], "not_run")
