"""Tests for the SDK's Crust package (crust/).

Every Crust case runs through BOTH the reference interpreter and
the compiled Python backend; the two must agree. The compiled
edgenet_txv2 policy is additionally checked against Crust core.py
itself (identical receipts). Vendored stdlib copies are hash-checked
against the upstream Crust stdlib when a checkout is available.
"""
import hashlib
import importlib.util
import os
import sys
import unittest
from pathlib import Path

CRUST_DIR = Path(__file__).resolve().parents[1]
HOME = Path(os.environ.get("CRUST_HOME", CRUST_DIR.parents[1] / "crust-lang"))
sys.path.insert(0, str(HOME))

from compiler import interp  # noqa: E402
from compiler.codegen_py import generate_python  # noqa: E402
from compiler.parser import parse_source  # noqa: E402
from compiler.typecheck import check_module  # noqa: E402
import core as core_mod  # noqa: E402

EDGENET = "wnK3YuJPu95kQmNkCsSNZVphQBANPDxqXVrwBQndFWk"
CLAWD = "BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP"


def load(name):
    src = (CRUST_DIR / "src" / f"{name}.crust").read_text()
    module = parse_source(src)
    protections = check_module(module)
    text = generate_python(module, protections)
    tmp = CRUST_DIR / "build" / f"_test_{name}.py"
    tmp.parent.mkdir(exist_ok=True)
    tmp.write_text(text)
    spec = importlib.util.spec_from_file_location(f"crust_{name}", tmp)
    gen = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(gen)
    return interp.load_module(src), gen


def outcome(fn, *args):
    try:
        return ("ok", fn(*args))
    except Exception as exc:  # noqa: BLE001
        if type(exc).__name__ == "CrustTrap":
            return ("trap", str(exc))
        raise


class Both:
    def __init__(self, module, gen):
        self.module, self.gen = module, gen

    def __call__(self, fn, *args):
        a = outcome(interp.call, self.module, fn, *args)
        b = outcome(getattr(self.gen, fn), *args)
        assert a == b, f"{fn}{args}: interp {a} != compiled {b}"
        return a


class TxV2Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.module, cls.gen = load("txv2_policy")
        cls.both = Both(cls.module, cls.gen)

    def test_payload_limit(self):
        b = self.both
        self.assertEqual(b("txv2_max_payload"), ("ok", 8192))
        self.assertEqual(b("payload_within_limit", 3906), ("ok", True))   # Bunkr fixture
        self.assertEqual(b("payload_within_limit", 8192), ("ok", True))
        self.assertEqual(b("payload_within_limit", 8193), ("ok", False))
        self.assertEqual(b("payload_within_limit", 0), ("ok", False))

    def test_clusters(self):
        b = self.both
        self.assertEqual(b("classify_cluster", EDGENET), ("ok", "edgenet"))
        self.assertEqual(b("classify_cluster", CLAWD), ("ok", "clawd-chain"))
        self.assertEqual(b("classify_cluster", "unknown")[0], "trap")
        self.assertEqual(b("cluster_known", EDGENET), ("ok", True))
        self.assertEqual(b("cluster_known", "unknown"), ("ok", False))
        self.assertEqual(b("is_edgenet", EDGENET), ("ok", True))
        self.assertEqual(b("is_edgenet", CLAWD), ("ok", False))

    def test_validate_tx_policy(self):
        b = self.both
        self.assertEqual(b("validate_tx_policy", EDGENET, 3906, "offline"), ("ok", True))
        self.assertEqual(b("validate_tx_policy", CLAWD, 100, "fixture"), ("ok", True))
        self.assertEqual(b("validate_tx_policy", EDGENET, 3906, "live"), ("ok", False))
        self.assertEqual(b("validate_tx_policy", EDGENET, 8193, "offline"), ("ok", False))
        self.assertEqual(b("validate_tx_policy", "unknown", 100, "offline"), ("ok", False))
        self.assertEqual(b("validate_tx_policy", EDGENET, 0, "offline"), ("ok", False))

    def test_policy_receipts_match_core(self):
        # core.lower (the legacy P0 path) accepts policy-only sources;
        # extract the policy declaration from the mixed module.
        src = (CRUST_DIR / "src" / "txv2_policy.crust").read_text()
        start = src.index("policy edgenet_txv2")
        depth = 0
        end = start
        for i in range(src.index("{", start), len(src)):
            depth += {"{": 1, "}": -1}.get(src[i], 0)
            if depth == 0:
                end = i + 1
                break
        p, t = core_mod.lower(src[start:end])
        self.assertEqual(p.name, "edgenet_txv2")
        q = core_mod.Quote("request:1", "recipient:1")
        e = core_mod.Evidence(t, "receipt:1", q.request, q.recipient, "sol",
                              p.amount, "finalized")
        _, expected = core_mod.evaluate(p, t, q, e)
        qd = {"request": q.request, "recipient": q.recipient}
        ed = {"target": e.target.value, "receipt_id": e.receipt_id,
              "request": e.request, "recipient": e.recipient, "asset": e.asset,
              "amount": e.amount.atoms, "evidence_kind": e.evidence_kind}
        used, got = self.gen.evaluate(qd, ed)
        self.assertEqual(expected, got)
        _, replay = core_mod.evaluate(p, t, q, e, core_mod.State(tuple(used)))
        _, got_replay = self.gen.evaluate(qd, ed, used)
        self.assertEqual(replay, got_replay)
        self.assertEqual(got_replay["verdict"], "already_consumed")


class VendoredStdlibTests(unittest.TestCase):
    def test_vendored_copies_match_upstream(self):
        for name in ["chains", "amounts", "policy"]:
            vendored = CRUST_DIR / "src" / f"{name}.crust"
            upstream = HOME / "stdlib" / f"{name}.crust"
            if not upstream.exists():
                self.skipTest("upstream Crust checkout not available")
            self.assertEqual(hashlib.sha256(vendored.read_bytes()).hexdigest(),
                             hashlib.sha256(upstream.read_bytes()).hexdigest(),
                             f"{name}.crust differs from upstream stdlib")

    def test_vendored_chains_runs(self):
        module, gen = load("chains")
        both = Both(module, gen)
        self.assertEqual(both("profile_asset", "solana.edgenet"), ("ok", "sol"))
        self.assertEqual(both("profile_executes", "bitcoin.fixture"), ("ok", False))
        self.assertEqual(both("require_fixture", "live"), ("ok", False))


if __name__ == "__main__":
    unittest.main()
