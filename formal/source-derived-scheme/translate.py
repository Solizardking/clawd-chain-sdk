"""Restricted, fail-closed source-to-Lean translation for two pure functions.

Not a verified Rust frontend. Only the exact reviewed syntax subset is accepted.
The source is independently pinned by CI; the generated definitions never call
the Lean specification.
"""
import argparse
import re
from pathlib import Path

def require(condition, message):
    if not condition:
        raise ValueError(message)

def translate(source):
    # This subset has no block comments or string literals in the translated bodies.
    clean = re.sub(r"//[^\n]*", "", source)
    require(len(re.findall(r"\bpub struct SchemeId\s*\(\s*pub u16\s*\)\s*;", clean)) == 1,
            "unsupported SchemeId representation")
    constants = {}
    for name, value in re.findall(r"\bpub const ([A-Z0-9_]+)\s*:\s*Self\s*=\s*Self\((0x[0-9a-fA-F]+|[0-9]+)\)\s*;", clean):
        require(name not in constants, "duplicate constant")
        number = int(value, 16 if value.startswith("0x") else 10)
        require(0 <= number < 65536, "constant outside u16")
        constants[name] = number
    require(len(constants) == 8 and len(set(constants.values())) == 8, "unexpected constant inventory")
    pattern = r"pub fn public_key_len\(self\)\s*->\s*Option<usize>\s*\{\s*match self\s*\{([^{}]*)\}\s*\}"
    matches = re.findall(pattern, clean)
    require(len(matches) == 1, "unsupported public_key_len body")
    arms = [a.strip() for a in matches[0].split(",") if a.strip()]
    require(arms and re.fullmatch(r"_\s*=>\s*None", arms[-1]), "missing final wildcard")
    seen = set()
    cases = []
    for arm in arms[:-1]:
        m = re.fullmatch(r"(Self::[A-Z0-9_]+(?:\s*\|\s*Self::[A-Z0-9_]+)*)\s*=>\s*Some\(([0-9]+)\)", arm)
        require(m is not None, "unsupported match arm: " + arm)
        n = int(m[2])
        require(0 <= n < 65536, "length outside supported integer range")
        for name in re.findall(r"Self::([A-Z0-9_]+)", m[1]):
            require(name in constants, "unresolved constant")
            value = constants[name]
            require(value not in seen, "duplicate match pattern")
            seen.add(value)
            cases.append(f"  | {value} => some {n}")
    require(len(cases) == 4, "unexpected arm inventory")
    require(len(re.findall(r"pub fn is_registrable\(self\)\s*->\s*bool\s*\{\s*self\.public_key_len\(\)\.is_some\(\)\s*\}", clean)) == 1,
            "unsupported is_registrable body")
    return "\n".join([
        "import PqRegistry.Scheme",
        "namespace SourceDerivedScheme",
        "def rustPublicKeyLen : Nat → Option Nat",
        *cases, "  | _ => none",
        "def rustRegistrable (s : Nat) : Bool := (rustPublicKeyLen s).isSome",
        "theorem keyLen_agrees (s : UInt16) :",
        "    rustPublicKeyLen s.toNat = PqRegistry.publicKeyLen s.toNat := by",
        "  rfl",
        "theorem registrable_agrees (s : UInt16) :",
        "    rustRegistrable s.toNat = PqRegistry.registrable s.toNat := by",
        "  rfl",
        "#print axioms keyLen_agrees",
        "#print axioms registrable_agrees",
        "end SourceDerivedScheme", ""
    ])

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("source", type=Path)
    p.add_argument("output", type=Path)
    args = p.parse_args()
    args.output.write_text(translate(args.source.read_text()), encoding="utf-8")
