"""Trusted, restricted projection of the historical successful remove effect."""
import argparse
import re
from pathlib import Path

def translate(source):
    compact = re.sub(r"\s+", "", re.sub(r"//[^\n]*", "", source))
    branch = (
        "RegistryInstruction::Remove=>{"
        "letold=ctx.record.ok_or(RegistryError::NotRegistered)?;"
        "check_owner(old)?;"
        "Ok(Effect::Closed{refund:ctx.record_lamports,})}"
    )
    if compact.count(branch) != 1:
        raise ValueError("unsupported remove branch")
    return """import PqRegistry.Model

namespace SourceDerivedRemove
open PqRegistry

-- The pure Rust reference effect reports a refund, not a runtime transfer.
def rustClosed (balance : Nat) : Nat := balance

def interpretClosed (s : PqRegistry.State) (a p : Bytes) (refund : Nat) :
    PqRegistry.State :=
  { records := update s.records a none
    lamports := fun x => if x = a then s.lamports a + refund
                         else if x = p then 0 else s.lamports x }

theorem removeEffect_agrees (s : PqRegistry.State) (c : PqRegistry.Call)
    (old : PqRegistry.Record)
    (hOld : s.records c.authority = some old)
    (hOwner : old.authority = c.authority)
    (hWrite : c.authorityWritable = true) :
    stepRemove s c = .ok
      (interpretClosed s c.authority c.recordAddr
        (rustClosed (s.lamports c.recordAddr))) := by
  simp [stepRemove, load, hOld, hOwner, hWrite, interpretClosed, rustClosed]

theorem closed_conserves_pair (s : PqRegistry.State) (a p : Bytes)
    (hDistinct : p ≠ a) :
    let t := interpretClosed s a p (rustClosed (s.lamports p))
    t.lamports a + t.lamports p = s.lamports a + s.lamports p := by
  simp [interpretClosed, rustClosed, hDistinct]

#print axioms removeEffect_agrees
#print axioms closed_conserves_pair
end SourceDerivedRemove
"""

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("source", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    a.output.write_text(translate(a.source.read_text()), encoding="utf-8")
