import PqRegistry.Model

namespace LifecycleDomain

open PqRegistry

/- Synthetic successful lifecycles only. No actual runtime calls. -/
def requireOk (x : Except PqRegistry.Err PqRegistry.State) : IO PqRegistry.State :=
  match x with
  | .ok s => pure s
  | .error _ => throw (IO.userError "synthetic model transition failed")

def requireRecord (x : Option PqRegistry.Record) : IO PqRegistry.Record :=
  match x with
  | some r => pure r
  | none => throw (IO.userError "expected record")

def run : IO Unit := do
  let ids : List Nat := [1, 16, 17, 32]
  for mask in [1:16] do
    for seed in [0:4] do
      let a : Bytes := List.replicate 32 (UInt8.ofNat (seed + 1))
      let p : Bytes := List.replicate 32 255
      let schemes := ((List.range 4).filter (fun i => (mask / 2 ^ i) % 2 == 1)).map (fun i => ids[i]!)
      let c1 : Bytes := List.replicate 32 42
      let c2 : Bytes := List.replicate 32 43
      let rent := 1000 + seed * 100
      let initial := 10000 + seed * 1000
      let slot := 100 + seed * 10
      let env : PqRegistry.Env := {
        derive := fun _ => p
        rentMin := fun _ => rent
        slot := slot
      }
      let ctx : PqRegistry.Call := {
        authority := a
        authoritySigned := true
        authorityWritable := true
        recordAddr := p
        recordWritable := true
        systemProgram := true
      }
      let s0 : PqRegistry.State := {
        records := fun _ => none
        lamports := fun x => if x = a then initial else 0
      }
      let s1 ← requireOk (PqRegistry.step env s0 ctx (.register c1 schemes))
      let r1 ← requireRecord (s1.records a)
      let s2 ← requireOk (PqRegistry.step { env with slot := slot + 1 } s1 ctx (.replace c2 schemes))
      let r2 ← requireRecord (s2.records a)
      let s3 ← requireOk (PqRegistry.step { env with slot := slot + 2 } s2 ctx .remove)
      if (s3.records a).isSome || s3.lamports a != initial || s3.lamports p != 0 then
        throw (IO.userError "synthetic close mismatch")
      IO.println (String.intercalate "," [toString mask, toString seed,
        toHex (encode r1), toString (s1.lamports p), toHex (encode r2),
        toString (s2.lamports p), toString (s3.lamports a), toString (s3.lamports p)])

end LifecycleDomain

def main : IO Unit := LifecycleDomain.run
