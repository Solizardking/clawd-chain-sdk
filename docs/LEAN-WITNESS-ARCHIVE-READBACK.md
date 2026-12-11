# LEAN Witness v1 — replay archive readback

The replay archive from SDK CI run 48897730712, artifact 16580294883, was downloaded and its raw ZIP bytes independently hashed in a separate local environment. The 7,452-byte ZIP matched the GitHub-reported SHA-256. Its eight unique entries include evidence.sha256 and seven files named by that inventory. Each of the seven file digests matched; no files were extracted or executed. The archive's source.txt identifies ece23f5e7091f4748aca459a566fe55c4236f6f1, the toolchain log identifies Lean 4.36.0 and the expected kernel commit, and the audit log reports 91 declarations. The source inventory lists 68 paths; their actual source bytes were not independently checked here.

See the machine-readable archive-readback record. These hashes bind the bytes observed in this check, not the truth of their assertions. The archive and inventories remain unsigned. The theorem statement manifest, assumptions inventory, independent reviewer report and reviewed signer identity are not yet established. No authenticated receipt or runtime certificate has been issued.

AXIOM and HADES may present this as archive integrity checked, separately from proof replay and signer authentication. ZEUS and Clawd Wallet must treat it as informational. No signing, deployment or on-chain action is authorized by this evidence.
