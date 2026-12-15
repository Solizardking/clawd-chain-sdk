"""Recognize the historical successful register effect branch.

This is a trusted restricted lowering, not a Rust semantics frontend.
The generated proof compares the mathematical successful effect with the
abstract Lean register step under explicit preconditions.
"""
import argparse
import re
from pathlib import Path

def translate(source):
    compact = re.sub(r"\s+", "", re.sub(r"//[^\n]*", "", source))
    branch = (
        "RegistryInstruction::Register{commitment,schemes,}=>{"
        "ifctx.record.is_some(){returnErr(RegistryError::AlreadyRegistered);}"
        "lettop_up=ctx.required_deposit.saturating_sub(ctx.record_lamports);"
        "ifctx.authority_lamports<top_up{returnErr(RegistryError::InsufficientDeposit);}"
        "letrecord=RegistryRecord{authority:ctx.authority.to_bytes(),"
        "commitment:*commitment,schemes:schemes.clone(),"
        "deposit_lamports:ctx.required_deposit,registered_slot:ctx.slot,updated_slot:ctx.slot,};"
        "record.pack()?;Ok(Effect::Created{record,deposit:top_up,})}"
    )
    if compact.count(branch) != 1:
        raise ValueError("unsupported register branch")
    return """import PqRegistry.Model

namespace SourceDerivedRegister
open PqRegistry

-- Mathematical projection of the successful Rust reference effect.
def rustCreated (a com : Bytes) (sch : List Nat) (rent bal slot : Nat) :
    PqRegistry.Record × Nat :=
  ({ authority := a, commitment := com, schemes := sch, deposit := rent,
     registeredSlot := slot, updatedSlot := slot }, rent - bal)

-- Apply that effect to the mathematical state, not Solana account memory.
def interpretCreated (s : PqRegistry.State) (a p : Bytes)
    (effect : PqRegistry.Record × Nat) : PqRegistry.State :=
  { records := update s.records a (some effect.1)
    lamports := move s.lamports a p effect.2 }

theorem registerEffect_agrees (env : PqRegistry.Env) (s : PqRegistry.State)
    (c : PqRegistry.Call) (com : Bytes) (sch : List Nat)
    (hSys : c.systemProgram = true)
    (hEmpty : s.records c.authority = none)
    (hWrite : c.authorityWritable = true)
    (hValid : validateSchemes sch = .ok ())
    (hFunds : env.rentMin RECORD_LEN - s.lamports c.recordAddr ≤ s.lamports c.authority) :
    stepRegister env s c com sch = .ok
      (interpretCreated s c.authority c.recordAddr
        (rustCreated c.authority com sch (env.rentMin RECORD_LEN)
          (s.lamports c.recordAddr) env.slot)) := by
  have htop : (if s.lamports c.recordAddr = 0 then env.rentMin RECORD_LEN
      else env.rentMin RECORD_LEN - s.lamports c.recordAddr) =
        env.rentMin RECORD_LEN - s.lamports c.recordAddr := by
    by_cases h : s.lamports c.recordAddr = 0
    · simp [h]
    · simp [h]
  simp [stepRegister, hSys, hEmpty, hWrite, hValid, htop,
    Nat.not_lt.mpr hFunds, interpretCreated, rustCreated]

#print axioms registerEffect_agrees
end SourceDerivedRegister
"""

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("source", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    a.output.write_text(translate(a.source.read_text()), encoding="utf-8")
