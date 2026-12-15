"""Restricted decoder image adapter for the exact historical Rust body.

The recognized syntax is deliberately narrow. This is not a verified Rust
frontend, and does not establish Rust memory, error or panic semantics.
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
    require(re.findall(r"pubconstMAX_KEYS:usize=(\d+);", compact(lib)) == ["8"],
            "unsupported key count bound")
    fields = ("pubstructRegistryRecord{pubauthority:[u8;32],"
              "pubcommitment:[u8;32],pubschemes:Vec<SchemeId>,"
              "pubdeposit_lamports:u64,pubregistered_slot:u64,pubupdated_slot:u64,}")
    require(s.count(fields) == 1, "unsupported record field representation")
    m = re.search(r'implRegistryRecord\{pubconstDISCRIMINATOR:\[u8;8\]=\*b"([A-Z0-9]{8})";pubconstVERSION:u8=(\d+);pubconstLEN:usize=(\d+);', s)
    require(m is not None, "unsupported record constants")
    disc, version, size = m[1], int(m[2]), int(m[3])
    require(0 <= version < 256 and size == 120, "unsupported record constants")
    body = ("pubfnunpack(b:&[u8])->Result<Self,RegistryError>{"
            "letbad=RegistryError::InvalidAccountData;"
            "ifb.len()!=Self::LEN||b[0..8]!=Self::DISCRIMINATOR||b[8]!=Self::VERSION{returnErr(bad);}"
            "letn=b[9]asusize;"
            "ifn==0||n>MAX_KEYS||b[10..16].iter().any(|&x|x!=0){returnErr(bad);}"
            "letu64_at=|o:usize|u64::from_le_bytes(b[o..o+8].try_into().unwrap());"
            "letschemes:Vec<SchemeId>=(0..n).map(|i|SchemeId(u16::from_le_bytes([b[80+2*i],b[81+2*i]]))).collect();"
            "ifb[80+2*n..96].iter().any(|&x|x!=0){returnErr(bad);}"
            "validate_scheme_list(&schemes).map_err(|_|bad)?;"
            "Ok(Self{authority:b[16..48].try_into().unwrap(),"
            "commitment:b[48..80].try_into().unwrap(),schemes,"
            "deposit_lamports:u64_at(96),registered_slot:u64_at(104),updated_slot:u64_at(112),})}")
    require(s.count(body) == 1, "unsupported unpack body")
    disc_list = ", ".join(str(ord(c)) for c in disc)
    return "\n".join([
        "import PqRegistry.Record",
        "namespace SourceDerivedDecode",
        "open PqRegistry",
        "-- Option projection: the recognized InvalidAccountData cases map to none.",
        "def rustDecodeImage (b : Bytes) : Option PqRegistry.Record :=",
        f"  if b.length ≠ {size} then none",
        f"  else if slice b 0 8 ≠ [{disc_list}] then none",
        f"  else if b[8]! ≠ {version} then none",
        "  else",
        "    let n := b[9]!.toNat",
        "    if n = 0 ∨ n > 8 then none",
        "    else if (slice b 10 6).any (· ≠ 0) then none",
        "    else",
        "      let schemes := (List.range n).map fun i => readLe (slice b (80 + 2 * i) 2)",
        "      if (slice b (80 + 2 * n) (16 - 2 * n)).any (· ≠ 0) then none",
        "      else if validSchemes schemes = false then none",
        "      else some {",
        "        authority := slice b 16 32",
        "        commitment := slice b 48 32",
        "        schemes",
        "        deposit := readLe (slice b 96 8)",
        "        registeredSlot := readLe (slice b 104 8)",
        "        updatedSlot := readLe (slice b 112 8) }",
        "theorem decodeImage_agrees (b : Bytes) :",
        "    rustDecodeImage b = PqRegistry.decode b := by",
        "  rfl",
        "-- Arithmetic obligations for the dynamic ranges, not a Rust safety proof.",
        "theorem schemeRange_bounds (n i : Nat) (hn : n ≤ 8) (hi : i < n) :",
        "    80 + 2 * i + 2 ≤ 96 ∧ 80 + 2 * n ≤ 96 := by",
        "  omega",
        "#print axioms decodeImage_agrees",
        "#print axioms schemeRange_bounds",
        "end SourceDerivedDecode", ""
    ])

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("state", type=Path)
    p.add_argument("lib", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    a.output.write_text(translate(a.state.read_text(), a.lib.read_text()), encoding="utf-8")
