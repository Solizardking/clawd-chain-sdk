// Offline cross-check for the two checked-in, unsigned SDK evidence records.
// This is not a proof verifier, a wallet feature flag, or a signature API.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

function summarizeBunkerEvidence(record, verifier) {
  const reject = (message) => { throw new Error(message); };
  if (record?.schema !== "clawd.hybrid.research-evidence.v1" ||
      record.classification !== "SCOPED_RESEARCH" ||
      verifier?.schema !== "clawd.research.verifier-evidence.v1" ||
      verifier.classification !== "TESTED") reject("unexpected evidence schema or scope");

  const release = [
    "concreteImplementationCorrespondence", "runtimeAtomicity",
    "validatorTransportValidated", "independentReviewComplete",
    "formalRuntimeCertificateIssued", "onChainAuthorizationAttested",
    "productionAuthorized", "devnetRehearsed",
  ];
  if (!release.every((key) => record.release?.[key] === false) ||
      !["productionAuthorized", "deployed", "independentReviewComplete",
        "universalImplementationCorrespondenceProved"].every((key) => verifier[key] === false) ||
      !["signed", "independentlyReplayed", "artifactContentsIndependentlyHashed"]
        .every((key) => record.integrity?.[key] === false)) {
    reject("evidence is not unsigned, unreleased research");
  }

  const { modelAudit: model, verifier: test, transport } = record;
  const hex = (s, n) => typeof s === "string" && s.length === n && /^[a-f0-9]+$/.test(s);
  const positive = (n) => Number.isSafeInteger(n) && n > 0;
  if (model?.status !== "PASSED" || !hex(model.sourceCommit, 40) ||
      !positive(model.declarations) || model.unauthorizedAxioms !== 0 ||
      !positive(model.workflowRun) || test?.status !== "PASSED_TESTS" ||
      !hex(test.sourceCommit, 40) || !hex(test.elfSha256, 64) ||
      !positive(test.workflowRun) || !positive(test.artifact) || !positive(test.vectors) ||
      transport?.status !== "PASSED_OFFLINE_SERIALIZATION" ||
      !positive(transport.workflowRun) || !positive(transport.payloadBytes) ||
      !positive(transport.serializedBytes) || transport.serializedBytes < transport.payloadBytes) {
    reject("missing or inconsistent research observation");
  }

  const run = "https://github.com/Solizardking/clawd-chain-sdk/actions/runs/" + test.workflowRun;
  if (verifier.upstream?.commit !== test.sourceCommit ||
      verifier.compiler?.sha256 !== test.elfSha256 ||
      verifier.workflow !== run || verifier.artifact !== run + "/artifacts/" + test.artifact ||
      verifier.vectors?.total !== test.vectors ||
      verifier.verifierPayloadBytes !== transport.payloadBytes) {
    reject("verifier pin differs across SDK evidence records");
  }

  return {
    schema: "clawd.bunker.evidence-summary.v1",
    classification: "RESEARCH_ONLY",
    signingEnabled: false,
    fundsEnabled: false,
    independentEvidenceVerified: false,
    modelReplay: { declarations: model.declarations, workflowRun: model.workflowRun },
    syntheticVerifier: { elfSha256: test.elfSha256, vectors: test.vectors, workflow: run },
    offlineTransport: { serializedBytes: transport.serializedBytes, workflowRun: transport.workflowRun },
    outstanding: release,
  };
}

const args = process.argv.slice(2);
if (args.length && (args.length !== 1 || args[0] !== "--self-test")) {
  throw new Error("Usage: node scripts/clawd/bunker_evidence_preflight.mjs [--self-test]");
}
const read = (file) => JSON.parse(readFileSync(new URL("../../docs/evidence/" + file, import.meta.url), "utf8"));
const record = read("hybrid-research-evidence-v1.json");
const verifier = read("fndsa-canonical-conformance.json");
const summary = summarizeBunkerEvidence(record, verifier);
if (args[0] === "--self-test") {
  assert.equal(summary.signingEnabled, false);
  assert.equal(summary.fundsEnabled, false);
  assert.equal(summary.independentEvidenceVerified, false);
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>delete a.release.productionAuthorized)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "missing production gate");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>b.deployed=true)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "claimed deployment");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>a.release.onChainAuthorizationAttested=true)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "claimed attestation");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>a.integrity.artifactContentsIndependentlyHashed=true)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "claimed independent hash");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>b.compiler.sha256="a".repeat(64))(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "changed verifier digest");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>a.verifier.workflowRun++)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "changed workflow");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>a.verifier.vectors=0)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "empty vector suite");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>a.transport.serializedBytes=1)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "invalid transport dimensions");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>b.verifierPayloadBytes++)(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "changed payload size");
  }
  {
    const a = structuredClone(record), b = structuredClone(verifier);
    ((a,b)=>a.schema="unknown")(a, b);
    assert.throws(() => summarizeBunkerEvidence(a, b), "unknown schema");
  }
  console.log("11 Bunker evidence cases passed");
} else {
  console.log(JSON.stringify(summary, null, 2));
}
