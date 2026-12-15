import PqRegistry.Scheme

/- Host-side exhaustive comparison input; not a Rust semantics translation. -/
def main : IO Unit := do
  for i in [0:65536] do
    let n := match PqRegistry.publicKeyLen i with
      | some n => toString n
      | none => "none"
    let r := if PqRegistry.registrable i then "1" else "0"
    IO.println s!"{i},{n},{r}"
