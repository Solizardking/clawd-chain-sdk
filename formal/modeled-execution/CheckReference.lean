import PqRegistry.Model

open PqRegistry

def main (args : List String) : IO Unit := do
  let [dir] := args | throw (IO.userError "expected fixture directory")
  let read (name : String) : IO Bytes := do
    let b ← IO.FS.readBinFile (dir ++ "/" ++ name)
    pure b.data.toList
  let a ← read "authority.bin"
  let p ← read "record-address.bin"
  let oldBytes ← read "old-record.bin"
  let input ← read "instruction.bin"
  let expected ← read "expected-record.bin"
  let some old := decode oldBytes | throw (IO.userError "bad fixture record")
  let .ok ix := unpack input | throw (IO.userError "bad fixture instruction")
  let env : PqRegistry.Env := {
    derive := fun _ => p
    rentMin := fun _ => 1726080
    slot := 200
  }
  let c : PqRegistry.Call := {
    authority := a
    authoritySigned := true
    authorityWritable := false
    recordAddr := p
    recordWritable := true
    systemProgram := false
  }
  let s : PqRegistry.State := {
    records := fun x => if x = a then some old else none
    lamports := fun x => if x = a then 10000000 else if x = p then 1726080 else 0
  }
  let .ok post := step env s c ix | throw (IO.userError "model did not succeed")
  let some next := post.records a | throw (IO.userError "model record missing")
  if encode next != expected || post.lamports a != 10000000 || post.lamports p != 1726080 then
    throw (IO.userError "Lean/Rust reference mismatch")
  IO.FS.writeBinFile (dir ++ "/lean-expected.bin") (ByteArray.mk (encode next).toArray)
  IO.println "PASS: Lean and Rust reference positive replace agree"
