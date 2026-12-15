import PqRegistry.Commitment

/- Finite comparison of synthetic, length-correct public-key byte strings.
   Not a proof of SHA-256 security, signature validity or Rust semantics. -/
def main : IO Unit := do
  let ids : List Nat := [1, 16, 17, 32]
  let lengths : List Nat := [897, 32, 32, 1312]
  for mask in [1:16] do
    for seed in [0:16] do
      let selected := (List.range 4).filter (fun i => (mask / 2 ^ i) % 2 == 1)
      let keys := selected.map fun i =>
        (ids[i]!, (List.range lengths[i]!).map fun j => UInt8.ofNat (seed * 17 + i * 31 + j))
      let authority : PqRegistry.Bytes := (List.range 32).map (fun j => UInt8.ofNat (seed * 13 + j))
      let leaves := keys.map fun (s, pk) => PqRegistry.leafHash s pk
      let root := PqRegistry.merkleRoot leaves
      let commitment := PqRegistry.authorityCommitment authority keys
      let fields := [toString mask, toString seed] ++ leaves.map PqRegistry.toHex ++
        [PqRegistry.toHex root, PqRegistry.toHex commitment]
      IO.println (String.intercalate "," fields)
