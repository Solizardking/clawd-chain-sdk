import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Program, AnchorProvider, Wallet, BN } from '@anchor-lang/core';
import { Keypair, PublicKey, Connection } from '@solana/web3.js';
import {
  CLAWD_CHAIN, PQ_REGISTRY_PROGRAM_ID, PQ_SCHEMES, decodePqRecord, findPqRecordAddress, hasScheme,
} from '../src/index.js';

const vectors = JSON.parse(readFileSync(new URL('../../../vectors/pq-key-registry-v1.json', import.meta.url)));
const idl = JSON.parse(readFileSync(new URL('../../programs/pq-gated-vault/idl/pq_gated_vault.json', import.meta.url)));

test('constants match the SDK vectors', () => {
  assert.equal(PQ_REGISTRY_PROGRAM_ID.toBase58(), vectors.program_id_base58);
  assert.equal(CLAWD_CHAIN.genesisHash, 'BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP');
});

test('record PDA and decoding match every vector case', () => {
  for (const c of vectors.cases) {
    const [pda, bump] = findPqRecordAddress(c.authority_base58);
    assert.equal(pda.toBase58(), c.record_pda_base58, c.name);
    assert.equal(bump, c.record_pda_bump, c.name);
    const rec = decodePqRecord(Buffer.from(c.record.bytes_hex, 'hex'));
    assert.equal(rec.authority.toBase58(), c.authority_base58);
    assert.equal(Buffer.from(rec.commitment).toString('hex'), c.commitment_hex);
    assert.deepEqual(rec.schemes, c.keys.map((k) => k.scheme_id).sort((a, b) => a - b));
  }
  const one = decodePqRecord(Buffer.from(vectors.cases[0].record.bytes_hex, 'hex'));
  assert.ok(hasScheme(one, PQ_SCHEMES.SLH_DSA_SHA2_128S));
  assert.throws(() => decodePqRecord(new Uint8Array(119)));
});

test('Anchor TS client resolves the PQ record PDA from the IDL', async () => {
  const owner = Keypair.generate();
  const provider = new AnchorProvider(new Connection(CLAWD_CHAIN.rpc), new Wallet(owner), {});
  const program = new Program(idl, provider);
  const [record] = findPqRecordAddress(owner.publicKey);
  const [vault] = PublicKey.findProgramAddressSync([Buffer.from('vault'), owner.publicKey.toBuffer()], program.programId);
  // The registry record inside the PqSigner composite resolves from the IDL;
  // Anchor TS does not resolve seeds that reference a composite's field, so
  // the vault is passed explicitly here.
  const ix = await program.methods
    .verifyPqKey(PQ_SCHEMES.SLH_DSA_SHA2_128S, Buffer.alloc(32), Buffer.from([0, 1, 0]))
    .accounts({ pq: { authority: owner.publicKey }, vault })
    .instruction();
  assert.deepEqual(ix.keys.map((k) => k.pubkey.toBase58()), [owner.publicKey, record, vault].map((k) => k.toBase58()));
  assert.equal(ix.programId.toBase58(), 'He7LC8f5WqY9mysYzxG6LL5NkpfuHNiE73twrVkwAntW');

  const w = await program.methods.withdraw(new BN(1)).accounts({ owner: owner.publicKey }).instruction();
  assert.deepEqual(w.keys.map((k) => k.pubkey.toBase58()), [owner.publicKey, vault, record].map((k) => k.toBase58()));
});
