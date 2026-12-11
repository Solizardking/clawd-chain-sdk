// Research evidence only. Never use this module to authorize execution.
import { createHash, createPublicKey, verify } from 'node:crypto';

export const SCHEMA = 'clawd.lean.witness.v1';
const fields = ['schema','scope','repository','sourceCommit','kernelVersion','kernelCommit','theoremManifestSha256','sourceInventorySha256','evidenceInventorySha256','archiveSha256','assumptionsSha256','workflowRun','artifactId','declarations','unauthorizedAxioms','reviewReportSha256','signerId','issuedAt','expiresAt'];
const hex = (s,n) => typeof s === 'string' && s.length === n && /^[a-f0-9]+$/.test(s);
const token = s => typeof s === 'string' && /^[A-Za-z0-9._-]{1,80}$/.test(s);
const positive = n => Number.isSafeInteger(n) && n > 0;
const date = s => typeof s === 'string' && /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(s) && Number.isFinite(Date.parse(s)) && new Date(s).toISOString().replace('.000Z','Z') === s;

export function canonicalWitness(r) {
  if (!r || typeof r !== 'object' || Array.isArray(r) ||
      Object.keys(r).length !== fields.length || fields.some(k => !Object.hasOwn(r,k))) throw new Error('schema fields');
  if (r.schema !== SCHEMA || r.scope !== 'LEAN_MODEL_AUDIT_ONLY' ||
      typeof r.repository !== 'string' || !/^[A-Za-z0-9_.-]{1,100}\/[A-Za-z0-9_.-]{1,100}$/.test(r.repository) ||
      !hex(r.sourceCommit,40) || !hex(r.kernelCommit,40) ||
      typeof r.kernelVersion !== 'string' || !/^\d{1,3}\.\d{1,3}\.\d{1,3}$/.test(r.kernelVersion) ||
      !token(r.signerId) || !positive(r.workflowRun) || !positive(r.artifactId) ||
      !positive(r.declarations) || r.unauthorizedAxioms !== 0 ||
      !date(r.issuedAt) || !date(r.expiresAt) || Date.parse(r.expiresAt) <= Date.parse(r.issuedAt)) throw new Error('invalid receipt');
  for (const k of fields.filter(k=>k.endsWith('Sha256'))) if (!hex(r[k],64)) throw new Error('invalid digest');
  // Fixed ordered JSON array of validated ASCII strings and safe integers.
  return Buffer.from(JSON.stringify(fields.map(k=>r[k])), 'utf8');
}

export function witnessSigningBytes(receipt) {
  return Buffer.concat([Buffer.from('CLAWD-LEAN-WITNESS-V1\0','ascii'),canonicalWitness(receipt)]);
}

export function verifyWitness(envelope, trust, now) {
  const rejected = reason => ({ authenticated:false, reason, executionAuthorized:false, runtimeCertificate:false });
  try {
    if (!envelope || Object.keys(envelope).length !== 2 || !Object.hasOwn(envelope,'receipt') || !Object.hasOwn(envelope,'signatureHex') || !hex(envelope.signatureHex,128)) return rejected('invalid envelope');
    const r = envelope.receipt;
    const bytes = witnessSigningBytes(r);
    if (!Number.isFinite(now) || now < Date.parse(r.issuedAt) || now >= Date.parse(r.expiresAt)) return rejected('outside validity');
    // Trust is operator-managed local configuration, never derived from the envelope.
    if (!(trust instanceof Map)) return rejected('no trusted registry');
    const t = trust.get(r.signerId);
    if (!t || t.enabled !== true || t.scope !== r.scope || t.repository !== r.repository ||
        !Number.isFinite(t.validFrom) || !Number.isFinite(t.validUntil) ||
        t.validFrom > Date.parse(r.issuedAt) || now < t.validFrom || now >= t.validUntil ||
        Date.parse(r.expiresAt) > t.validUntil) return rejected('untrusted signer');
    const key = createPublicKey(t.publicKeyPem);
    if (key.asymmetricKeyType !== 'ed25519') return rejected('unsupported key');
    const keyHash = createHash('sha256').update(key.export({type:'spki',format:'der'})).digest('hex');
    if (keyHash !== t.spkiSha256) return rejected('key pin mismatch');
    if (!verify(null,bytes,key,Buffer.from(envelope.signatureHex,'hex'))) return rejected('invalid signature');
    return { authenticated:true, scope:r.scope, signerId:r.signerId,
      receiptSha256:createHash('sha256').update(canonicalWitness(r)).digest('hex'),
      evidenceIndependentlyValidated:false, executionAuthorized:false, runtimeCertificate:false };
  } catch { return rejected('invalid witness'); }
}
