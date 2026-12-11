"""Offline draft codec. Never signs, authorizes, or sends transactions."""
from pathlib import Path
import struct
import unittest

MAGIC = b"CLAWD-PQ-AUTH-V1"
SIZE = 371
MAX = (1 << 64) - 1
FIXTURE = Path(__file__).resolve().parents[2] / "research/hybrid-wire/v1.hex"

def encode(ids, amount, epoch, nonce, expiry):
    if len(ids) != 10 or any(not isinstance(x, bytes) or len(x) != 32 for x in ids):
        raise ValueError("identifiers")
    vals = (amount, epoch, nonce, expiry)
    if any(type(v) is not int or not 0 <= v <= MAX for v in vals) or amount == 0 or nonce == MAX:
        raise ValueError("integers")
    return MAGIC + struct.pack("<HB", 1, 1) + b"".join(ids) + struct.pack("<QQQQ", *vals)

def decode(data):
    if len(data) != SIZE or data[:19] != MAGIC + bytes((1, 0, 1)):
        raise ValueError("header or length")
    ids = tuple(data[i:i+32] for i in range(19, 339, 32))
    vals = struct.unpack("<QQQQ", data[339:])
    if encode(ids, *vals) != data:
        raise ValueError("noncanonical")
    return ids, vals

class WireTests(unittest.TestCase):
    def setUp(self):
        self.ids = tuple(bytes([i])*32 for i in range(1, 11))
        self.vals = (0x0102030405060708, 2, 3, 4)
        self.golden = bytes.fromhex(FIXTURE.read_text().strip())

    def test_golden(self):
        self.assertEqual(encode(self.ids, *self.vals), self.golden)
        self.assertEqual(decode(self.golden), (self.ids, self.vals))

    def test_reject(self):
        invalid = [self.golden[:-1], self.golden+b"\0"]
        for i in (0, 16, 17, 18):
            b = bytearray(self.golden); b[i] ^= 0xff; invalid.append(bytes(b))
        for offset, value in ((339, bytes(8)), (355, b"\xff"*8)):
            b = bytearray(self.golden); b[offset:offset+8] = value; invalid.append(bytes(b))
        for b in invalid:
            with self.assertRaises(ValueError):
                decode(b)

    def test_bound_fields(self):
        for i in range(19, 371):
            b = bytearray(self.golden); b[i] ^= 1
            if bytes(b)[339:347] != bytes(8) and bytes(b)[355:363] != b"\xff"*8:
                ids, vals = decode(bytes(b))
                self.assertNotEqual((ids, vals), (self.ids, self.vals))
                self.assertEqual(encode(ids, *vals), bytes(b))

if __name__ == "__main__":
    unittest.main()
