"""Restricted translation of the historical successful RegistryRecord::pack image.

The exact reviewed body is recognized after whitespace normalization. This is
a trusted layout adapter, not a general Rust parser or memory semantics.
"""
import argparse
import re
from pathlib import Path

def require(condition, message):
    if not condition:
        raise ValueError(message)

def compact(s):
    return re.sub(r"\s+", "", re.sub(r"//[^\n]*", "", s))

def translate(state, lib):
    s = compact(state)
    k = re.findall(r"pubconstMAX_KEYS:usize=(\d+);", compact(lib))
    require(k == ["8"], "unsupported key count bound")
    fields = ("pubstructRegistryRecord{pubauthority:[u8;32],"
              "pubcommitment:[u8;32],pubschemes:Vec<SchemeId>,"
              "pubdeposit_lamports:u64,pubregistered_slot:u64,pubupdated_slot:u64,}")
    require(s.count(fields) == 1, "unsupported record field representation")
    m = re.search(r'implRegistryRecord\{pubconstDISCRIMINATOR:\[u8;8\]=\*b"([A-Z0-9]{8})";pubconstVERSION:u8=(\d+);pubconstLEN:usize=(\d+);', s)
    require(m is not None, "unsupported record constants")
    disc, version, size = m[1], int(m[2]), int(m[3])
    require(0 <= version < 256 and size == 120, "unsupported record constants")
    body = ("pubfnpack(&self)->Result<[u8;Self::LEN],RegistryError>{"
            "validate_scheme_list(&self.schemes)?;"
            "letmutb=[0u8;Self::LEN];"
            "b[0..8].copy_from_slice(&Self::DISCRIMINATOR);"
            "b[8]=Self::VERSION;"
            "b[9]=self.schemes.len()asu8;"
            "b[16..48].copy_from_slice(&self.authority);"
            "b[48..80].copy_from_slice(&self.commitment);"
            "for(i,s)inself.schemes.iter().enumerate(){"
            "b[80+2*i..82+2*i].copy_from_slice(&s.to_le_bytes());}"
            "b[96..104].copy_from_slice(&self.deposit_lamports.to_le_bytes());"
            "b[104..112].copy_from_slice(&self.registered_slot.to_le_bytes());"
            "b[112..120].copy_from_slice(&self.updated_slot.to_le_bytes());Ok(b)}")
    require(s.count(body) == 1, "unsupported pack body")
    disc_list = ", ".join(str(ord(c)) for c in disc)
    return "\n".join([
        "import PqRegistry.Record",
        "namespace SourceDerivedRecord",
        "open PqRegistry",
        "-- Successful image, assuming the stated widths and validated scheme list.",
        "def rustPackImage (r : PqRegistry.Record) : Bytes :=",
        f"  [{disc_list}] ++ [{version}, UInt8.ofNat r.schemes.length] ++ zeros 6 ++",
        "  r.authority ++ r.commitment ++",
        "  r.schemes.flatMap (leBytes 2) ++ zeros (2 * (8 - r.schemes.length)) ++",
        "  leBytes 8 r.deposit ++ leBytes 8 r.registeredSlot ++ leBytes 8 r.updatedSlot",
        "theorem packImage_agrees (r : PqRegistry.Record) :",
        "    rustPackImage r = PqRegistry.encode r := by",
        "  rfl",
        "#print axioms packImage_agrees",
        "end SourceDerivedRecord", ""
    ])

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("state", type=Path)
    p.add_argument("lib", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    a.output.write_text(translate(a.state.read_text(), a.lib.read_text()), encoding="utf-8")
