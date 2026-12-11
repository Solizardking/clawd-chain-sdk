import test from 'node:test';
import assert from 'node:assert/strict';
import {generateKeyPairSync,sign,createHash} from 'node:crypto';
import {SCHEMA,canonicalWitness,witnessSigningBytes,verifyWitness} from './witness.mjs';

// Disposable in-process key and fabricated digests. No real witness is issued.
const {publicKey,privateKey}=generateKeyPairSync('ed25519');
const now=Date.parse('2026-01-02T00:00:00Z');
const h='a'.repeat(64), c='b'.repeat(40);
const receipt={schema:SCHEMA,scope:'LEAN_MODEL_AUDIT_ONLY',repository:'example/research',sourceCommit:c,kernelVersion:'4.36.0',kernelCommit:c,theoremManifestSha256:h,sourceInventorySha256:h,evidenceInventorySha256:h,archiveSha256:h,assumptionsSha256:h,workflowRun:1,artifactId:2,declarations:91,unauthorizedAxioms:0,reviewReportSha256:h,signerId:'synthetic-reviewer',issuedAt:'2026-01-01T00:00:00Z',expiresAt:'2026-01-03T00:00:00Z'};
const envelope={receipt,signatureHex:sign(null,witnessSigningBytes(receipt),privateKey).toString('hex')};
const entry={enabled:true,scope:receipt.scope,repository:receipt.repository,validFrom:Date.parse('2025-12-31T00:00:00Z'),validUntil:Date.parse('2026-01-04T00:00:00Z'),publicKeyPem:publicKey.export({type:'spki',format:'pem'}),spkiSha256:createHash('sha256').update(publicKey.export({type:'spki',format:'der'})).digest('hex')};
const trust=new Map([[receipt.signerId,entry]]);
test('valid synthetic signature has research scope only',()=>{
  const v=verifyWitness(envelope,trust,now);
  assert.equal(v.authenticated,true);assert.equal(v.executionAuthorized,false);assert.equal(v.runtimeCertificate,false);assert.equal(v.evidenceIndependentlyValidated,false);
});
test('canonicalization ignores object insertion order',()=>assert.deepEqual(canonicalWitness(receipt),canonicalWitness(Object.fromEntries(Object.entries(receipt).reverse()))));
test('tampered digest and signature rejected',()=>{
  assert.equal(verifyWitness({...envelope,receipt:{...receipt,archiveSha256:'c'.repeat(64)}},trust,now).authenticated,false);
  assert.equal(verifyWitness({...envelope,signatureHex:'0'.repeat(128)},trust,now).authenticated,false);
});
test('unknown signer, revoked signer, wrong pin, wrong scope rejected',()=>{
  for(const t of [new Map(),new Map([[receipt.signerId,{...entry,enabled:false}]]),new Map([[receipt.signerId,{...entry,spkiSha256:'0'.repeat(64)}]]),new Map([[receipt.signerId,{...entry,scope:'OTHER'}]])]) assert.equal(verifyWitness(envelope,t,now).authenticated,false);
});
test('expired and future receipts rejected',()=>{
  for(const t of [Date.parse(receipt.expiresAt),Date.parse(receipt.issuedAt)-1]) assert.equal(verifyWitness(envelope,trust,t).authenticated,false);
});
test('unsupported versions, scope escalation, extra fields and malformed dates rejected',()=>{
  for(const r of [{...receipt,schema:'v2'},{...receipt,scope:'RUNTIME_CERTIFIED'},{...receipt,executionAuthorized:true},{...receipt,issuedAt:'2026-02-30T00:00:00Z'},{...receipt,unauthorizedAxioms:1}]) assert.equal(verifyWitness({...envelope,receipt:r},trust,now).authenticated,false);
});
