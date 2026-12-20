"""Fail-closed classification of a finalized upgradeable-loader readback.

Raw RPC snapshots are evidence from the chosen endpoint, not consensus proofs.
The archived ELF must be the exact previously pinned deployment artifact.
"""
import argparse
import base64
from hashlib import sha256
import json
from pathlib import Path
from struct import unpack_from

from solders.pubkey import Pubkey

MAINNET = "5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d"
HISTORICAL = "E47J9WGgbnTUE4fi5s9kfeq3cpgCGXV273itGNEA6weW"
HARNESS = "ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD"
PROGRAMDATA = "6t1r877ecxBE1aTwUoprFFiRDMNiqdkztDESeYigpiZT"
LOADER = "BPFLoaderUpgradeab1e11111111111111111111111"
ARCHIVE = "b8630c65d17731e4bb15538622cb9f4341b1db394600738be261fdc92c58518c"
SIZE = 77896
HISTORICAL_SLOT = 479201716
PROGRAMDATA_PREFIX = 45


def require(flag, label):
    if not flag:
        raise ValueError(label)


def result(reply, expected_id):
    require(type(reply) is dict and reply.get("jsonrpc") == "2.0"
            and type(reply.get("id")) is int and reply["id"] == expected_id
            and "error" not in reply and "result" in reply, "invalid RPC response")
    return reply["result"]


def payload(account, executable):
    require(type(account) is dict and account.get("owner") == LOADER
            and account.get("executable") is executable, "loader metadata mismatch")
    data = account.get("data")
    require(type(data) is list and len(data) == 2 and data[1] == "base64"
            and type(data[0]) is str and len(data[0]) <= 1_500_000, "invalid account encoding")
    return base64.b64decode(data[0], validate=True)


def inspect(genesis, snapshot, archive, *, archive_sha=ARCHIVE):
    require(result(genesis, 1) == MAINNET, "wrong RPC genesis")
    require(len(archive) == SIZE and sha256(archive).hexdigest() == archive_sha
            and archive.startswith(b"\x7fELF"), "archive differs from the reviewed ELF pin")
    pda, _ = Pubkey.find_program_address([bytes(Pubkey.from_string(HISTORICAL))],
                                         Pubkey.from_string(LOADER))
    require(str(pda) == PROGRAMDATA, "unexpected derived ProgramData address")
    snap = result(snapshot, 2)
    require(type(snap) is dict, "invalid snapshot")
    slot = snap.get("context", {}).get("slot")
    require(type(slot) is int and slot >= HISTORICAL_SLOT, "stale RPC context")
    accounts = snap.get("value")
    require(type(accounts) is list and len(accounts) == 2, "expected exactly two accounts")
    program, data = (payload(accounts[0], True), payload(accounts[1], False))
    require(len(program) == 36 and program[:4] == b"\x02\0\0\0"
            and program[4:] == bytes(pda), "program does not point to pinned ProgramData")
    require(len(data) >= PROGRAMDATA_PREFIX + SIZE
            and data[:4] == b"\x03\0\0\0" and data[12] in (0, 1), "invalid ProgramData")
    deployment_slot = unpack_from("<Q", data, 4)[0]
    require(HISTORICAL_SLOT <= deployment_slot <= slot, "invalid ProgramData slot")
    body = data[PROGRAMDATA_PREFIX:]
    require(body[:SIZE] == archive, "RPC executable differs from exact archive")
    require(not any(body[SIZE:]), "nonzero bytes beyond the pinned ELF")
    return {"schema":"clawd/p52b-loader-readback/v1","rpc_context_slot":slot,
            "deployment_slot":deployment_slot,"program_id":HISTORICAL,
            "historical_harness_id":HARNESS,"programdata":PROGRAMDATA,
            "elf_sha256":archive_sha, "exact_elf_bytes":SIZE,
            "zero_trailing_bytes":len(body)-SIZE,
            "authority":str(Pubkey.from_bytes(data[13:45])) if data[12] else None,
            "classification":"rpc-readback-not-consensus-proof",
            "lifecycle_correspondence":False,"pda_semantics_equivalent":False,
            "mainnet_activation_authorized":False}


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("genesis", type=Path)
    p.add_argument("snapshot", type=Path)
    p.add_argument("archive", type=Path)
    a = p.parse_args()
    try:
        print(json.dumps(inspect(json.loads(a.genesis.read_bytes()),
                                 json.loads(a.snapshot.read_bytes()),
                                 a.archive.read_bytes()), sort_keys=True,indent=2))
    except (ValueError, TypeError, AttributeError, OSError) as err:
        p.exit(2, f"unverified: {err}\n")
