import base64
from copy import deepcopy
from hashlib import sha256
import struct
import unittest
from solders.pubkey import Pubkey
from check_identity import *


def account(raw, executable):
    return dict(data=[base64.b64encode(raw).decode(),"base64"], owner=LOADER,executable=executable)


class Readback(unittest.TestCase):
    def setUp(self):
        self.archive = b"\x7fELF"+b"x"*(SIZE-4)
        self.genesis = dict(jsonrpc="2.0",id=1,result=MAINNET)
        self.data = struct.pack("<IQB",3,HISTORICAL_SLOT,0)+bytes(32)+self.archive
        self.accounts = [account(struct.pack("<I",2)+bytes(Pubkey.from_string(PROGRAMDATA)),True),
                         account(self.data+bytes(10),False)]
        self.snapshot = dict(jsonrpc="2.0",id=2,result=dict(context=dict(slot=HISTORICAL_SLOT+1),value=self.accounts))
    def read(self):
        return inspect(self.genesis,self.snapshot,self.archive,archive_sha=sha256(self.archive).hexdigest())
    def test_exact_and_padding(self):
        row=self.read()
        self.assertEqual(row["zero_trailing_bytes"],10)
        self.assertFalse(row["mainnet_activation_authorized"])
        self.assertNotEqual(row["program_id"],row["historical_harness_id"])
    def test_reject_swapped_address(self):
        self.accounts[0] = account(struct.pack("<I",2)+bytes(Pubkey.from_string(HARNESS)),True)
        with self.assertRaisesRegex(ValueError,"point"):
            self.read()
    def test_reject_modified_elf_and_nonzero_tail(self):
        for data in (self.data[:-1]+b"!",self.data+b"\0!"):
            self.accounts[1] = account(data,False)
            with self.assertRaises(ValueError):
                self.read()
    def test_wrong_chain_and_stale_slot(self):
        self.genesis["result"]="not-mainnet"
        with self.assertRaisesRegex(ValueError,"genesis"):
            self.read()
        self.genesis["result"]=MAINNET
        self.snapshot["result"]["context"]["slot"]=HISTORICAL_SLOT-1
        with self.assertRaisesRegex(ValueError,"stale"):
            self.read()
