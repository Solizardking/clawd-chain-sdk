-- Appended after regenerating all three source-derived modules.
namespace ComposedReference
open PqRegistry

def BranchReady (env : Env) (s : State) (c : Call) : Ix → Prop
  | .register _ sch =>
      c.systemProgram = true ∧ s.records c.authority = none ∧
      c.authorityWritable = true ∧ validateSchemes sch = .ok () ∧
      env.rentMin RECORD_LEN - s.lamports c.recordAddr ≤ s.lamports c.authority
  | .replace _ sch =>
      ∃ old, s.records c.authority = some old ∧ old.authority = c.authority ∧
        validateSchemes sch = .ok ()
  | .remove =>
      ∃ old, s.records c.authority = some old ∧ old.authority = c.authority ∧
        c.authorityWritable = true

-- Defined only for the successful projection; fallback is not error equivalence.
def project (env : Env) (s : State) (c : Call) : Ix → Except Err State
  | .register com sch =>
      .ok (SourceDerivedRegister.interpretCreated s c.authority c.recordAddr
        (SourceDerivedRegister.rustCreated c.authority com sch (env.rentMin RECORD_LEN)
          (s.lamports c.recordAddr) env.slot))
  | .replace com sch =>
      match s.records c.authority with
      | none => .error .notRegistered
      | some old => .ok (SourceDerivedReplace.interpretUpdated s c.authority
          (SourceDerivedReplace.rustUpdated old com sch env.slot))
  | .remove =>
      .ok (SourceDerivedRemove.interpretClosed s c.authority c.recordAddr
        (SourceDerivedRemove.rustClosed (s.lamports c.recordAddr)))

theorem successful_dispatch_agrees (env : Env) (s : State) (c : Call) (ix : Ix)
    (hSigned : c.authoritySigned = true)
    (hAddress : c.recordAddr = env.derive c.authority)
    (hWritable : c.recordWritable = true)
    (hBranch : BranchReady env s c ix) :
    step env s c ix = project env s c ix := by
  cases ix with
  | register com sch =>
    rcases hBranch with ⟨hs, he, hw, hv, hf⟩
    simpa [step, hSigned, hAddress, hWritable, project] using
      SourceDerivedRegister.registerEffect_agrees env s c com sch hs he hw hv hf
  | replace com sch =>
    rcases hBranch with ⟨old, ho, ha, hv⟩
    simpa [step, hSigned, hAddress, hWritable, project, ho] using
      SourceDerivedReplace.replaceEffect_agrees env s c old com sch ho ha hv
  | remove =>
    rcases hBranch with ⟨old, ho, ha, hw⟩
    simpa [step, hSigned, hAddress, hWritable, project] using
      SourceDerivedRemove.removeEffect_agrees s c old ho ha hw

#print axioms successful_dispatch_agrees
end ComposedReference
