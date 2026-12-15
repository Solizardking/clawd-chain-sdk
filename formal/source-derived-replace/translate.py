"""Recognize a reviewed successful replace branch in the pinned reference model.
Trusted restricted lowering, not a verified Rust frontend.
"""
import argparse
import re
from pathlib import Path

def translate(source):
    compact = re.sub(r"\s+", "", re.sub(r"//[^\n]*", "", source))
    branch = (
        "RegistryInstruction::Replace{commitment,schemes,}=>{"
        "letold=ctx.record.ok_or(RegistryError::NotRegistered)?;"
        "check_owner(old)?;"
        "letrecord=RegistryRecord{commitment:*commitment,schemes:schemes.clone(),"
        "updated_slot:ctx.slot,..old.clone()};"
        "record.pack()?;Ok(Effect::Updated{record})}"
    )
    if compact.count(branch) != 1:
        raise ValueError("unsupported replace branch")
    return """import PqRegistry.Model

namespace SourceDerivedReplace
open PqRegistry

-- Mathematical projection of the successful reference effect.
def rustUpdated (old : PqRegistry.Record) (com : Bytes) (sch : List Nat)
    (slot : Nat) : PqRegistry.Record :=
  { old with commitment := com, schemes := sch, updatedSlot := slot }

def interpretUpdated (s : PqRegistry.State) (a : Bytes)
    (r : PqRegistry.Record) : PqRegistry.State :=
  { s with records := update s.records a (some r) }

theorem replaceEffect_agrees (env : PqRegistry.Env) (s : PqRegistry.State)
    (c : PqRegistry.Call) (old : PqRegistry.Record) (com : Bytes) (sch : List Nat)
    (hOld : s.records c.authority = some old)
    (hOwner : old.authority = c.authority)
    (hValid : validateSchemes sch = .ok ()) :
    stepReplace env s c com sch = .ok
      (interpretUpdated s c.authority (rustUpdated old com sch env.slot)) := by
  simp [stepReplace, load, hOld, hOwner, hValid, interpretUpdated, rustUpdated]

theorem updated_preserves_fields (old : PqRegistry.Record) (com : Bytes)
    (sch : List Nat) (slot : Nat) :
    (rustUpdated old com sch slot).authority = old.authority ∧
    (rustUpdated old com sch slot).deposit = old.deposit ∧
    (rustUpdated old com sch slot).registeredSlot = old.registeredSlot := by
  exact ⟨rfl, rfl, rfl⟩

#print axioms replaceEffect_agrees
#print axioms updated_preserves_fields
end SourceDerivedReplace
"""

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("source", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    a.output.write_text(translate(a.source.read_text()), encoding="utf-8")
