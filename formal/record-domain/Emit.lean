import PqRegistry.Record

/- Finite host-side serialization observations, not a semantics translation. -/
def main : IO Unit := do
  let ids : List Nat := [1, 16, 17, 32]
  let bounds : List Nat := [0, 1, 255, 256, 4294967295, 4294967296, 18446744073709551615]
  let authority : PqRegistry.Bytes := (List.range 32).map UInt8.ofNat
  let commitment : PqRegistry.Bytes := (List.range 32).map (fun i => UInt8.ofNat (255 - i))
  for mask in [1:16] do
    let schemes := ((List.range 4).filter (fun i => (mask / 2 ^ i) % 2 == 1)).map (fun i => ids[i]!)
    for deposit in bounds do
      for registeredSlot in bounds do
        for updatedSlot in bounds do
          let record : PqRegistry.Record := { authority, commitment, schemes, deposit, registeredSlot, updatedSlot }
          let bytes := PqRegistry.encode record
          if bytes.length != 120 || PqRegistry.decode bytes != some record then
            throw (IO.userError "Lean record round trip failed")
          IO.println (PqRegistry.toHex bytes)
