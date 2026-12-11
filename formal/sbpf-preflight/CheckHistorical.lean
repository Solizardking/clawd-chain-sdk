import Svm.Spec.Runtime.ProgramLoad
import Svm.Spec.Sbpf.Verify

/-! Read-only preflight of an externally hash-checked ELF under the upstream
sBPF v3 example feature profile. This is an executable model check, not a
kernel proof of the program's behavior, a live runtime configuration check,
or an implementation-refinement certificate. -/

def main (args : List String) : IO UInt32 := do
  let [path] := args | throw (IO.userError "expected one ELF path")
  let bytes ← IO.FS.readBinFile path
  if bytes.size != 77896 then
    throw (IO.userError "historical artifact size mismatch")
  let features : Svm.FeatureSet :=
    { active := fun f => f != .virtual_address_space_adjustments }
  match Svm.Elf.load (Svm.Elf.configFor features false) bytes with
  | .error _ => throw (IO.userError "modeled ELF loader did not accept artifact")
  | .ok loaded =>
    let program := loaded.toProgram features false
    if program.version != .v3 || program.text.size == 0 then
      throw (IO.userError "expected nonempty modeled sBPF v3 program")
    match Svm.verify program with
    | .error _ => throw (IO.userError "modeled static verifier did not accept artifact")
    | .ok () =>
      IO.println "TESTED: historical ELF accepted by pinned modeled loader and static verifier"
      IO.println "Scope: modeled static acceptance only; semantic refinement and independent review pending"
      return 0
