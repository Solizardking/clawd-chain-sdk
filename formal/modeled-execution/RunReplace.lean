import Svm.Spec.Runtime.Executor

open Svm

-- Synthetic legacy-loader context, deliberately not a mainnet snapshot.
def main (args : List String) : IO Unit := do
  let [elfPath, dir] := args | throw (IO.userError "expected ELF and fixture directory")
  let read (name : String) : IO ByteArray := IO.FS.readBinFile (dir ++ "/" ++ name)
  let key (name : String) : IO Pubkey := do
    let b ← read name
    let some k := Pubkey.ofBytes? b | throw (IO.userError "invalid fixture pubkey")
    pure k
  let elf ← IO.FS.readBinFile elfPath
  unless elf.size == 77896 do throw (IO.userError "wrong ELF size")
  let program ← key "program-id.bin"
  let authority ← key "authority.bin"
  let record ← key "record-address.bin"
  let old ← read "old-record.bin"
  let input ← read "instruction.bin"
  let expected ← read "lean-expected.bin"
  let rustExpected ← read "expected-record.bin"
  unless expected == rustExpected do throw (IO.userError "reference images disagree")
  let features : FeatureSet := { active := fun f => f != .virtual_address_space_adjustments }
  let clock : ClockSysvar := {
    slot := 200
    epochStartTimestamp := 0
    epoch := 0
    leaderScheduleEpoch := 0
    unixTimestamp := 0
  }
  let sysvars : SysvarCache := { clockEntry := some ⟨clock, ClockSysvar.encode clock⟩ }
  let env : ExecEnv := {
    features := features
    sysvars := sysvars
    epochStakes := .unavailable
    slot := 200
  }
  let a : Account := { lamports := 10000000, data := .empty, owner := Pubkey.systemProgram, executable := false }
  let p : Account := { lamports := 1726080, data := old, owner := program, executable := false }
  let code : Account := { lamports := 1, data := elf, owner := Pubkey.bpfLoader, executable := true }
  let t : TxnCtx := {
    keys := #[authority, record, program]
    accounts := #[a, p, code]
    txnInstrData := #[input]
  }
  let instr : InstrInfo := {
    programIdx := 2
    accounts := #[⟨0, 0, false, true⟩, ⟨1, 1, true, false⟩]
    data := input
  }
  -- Only a valid synthetic instruction is evaluated. No signing or broadcast.
  let o := executeTopLevel env t instr 200000 0
  match o.result with
  | .ok () => pure ()
  | .error e => throw (IO.userError s!"modeled instruction error: {repr e}")
  | .gap g => throw (IO.userError s!"model gap: {repr g}")
  let some a' := o.txn.accounts[0]? | throw (IO.userError "missing authority")
  let some p' := o.txn.accounts[1]? | throw (IO.userError "missing record")
  let some code' := o.txn.accounts[2]? | throw (IO.userError "missing program")
  unless a'.lamports == a.lamports && a'.data == a.data && a'.executable == a.executable do
    throw (IO.userError "authority changed")
  unless p'.data == expected && p'.lamports == p.lamports && p'.executable == p.executable do
    throw (IO.userError "record differs from reference")
  unless code'.lamports == code.lamports && code'.data == code.data && code'.executable == code.executable do
    throw (IO.userError "program account changed")
  if a'.owner ≠ a.owner ∨ p'.owner ≠ p.owner ∨ code'.owner ≠ code.owner then
    throw (IO.userError "account owner changed")
  IO.FS.writeBinFile (dir ++ "/svm-observed.bin") p'.data
  IO.println s!"Remaining modeled CU: {o.cu}"
  IO.println "PASS: exact ELF positive replace matches Lean and Rust reference images"
