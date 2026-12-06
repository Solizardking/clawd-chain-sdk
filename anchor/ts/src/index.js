// Clawd Chain Anchor layer client (EXPERIMENTAL). Mirrors the Rust crates
// clawd-chain-cluster and clawd-pq-key-registry-interface.
import { Connection, PublicKey } from '@solana/web3.js';

export const CLAWD_CHAIN = Object.freeze({
  name: 'clawd-chain',
  validator: 'agave 4.3.2 + alpenglow',
  genesisHash: 'BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP',
  shredVersion: 1106,
  featureSet: 3383571666,
  rpc: 'https://rpc.clawdchain.trade',
  explorer: 'https://explorer.clawdchain.trade/explorer',
  faucet: 'https://faucet.clawdchain.trade',
  api: 'https://api.clawdchain.trade',
  mcp: 'https://mcp.clawdchain.trade/mcp',
  token: { symbol: 'CLAWD', decimals: 9 },
});

export const PQ_REGISTRY_PROGRAM_ID = new PublicKey('ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD');
export const PQ_RECORD_SEED = new TextEncoder().encode('pq-key-registry');
export const PQ_RECORD_LEN = 120;
export const PQ_RECORD_DISCRIMINATOR = new TextEncoder().encode('CLWDPQKR');

export const PQ_SCHEMES = Object.freeze({
  FN_DSA_512: 0x0001, // Falcon-512
  FN_DSA_1024: 0x0002,
  SLH_DSA_SHA2_128S: 0x0010,
  SLH_DSA_SHAKE_128S: 0x0011,
  ML_DSA_44: 0x0020,
});

/** Connection to Clawd Chain (or another URL). */
export function clawdConnection(url = CLAWD_CHAIN.rpc, commitment = 'confirmed') {
  return new Connection(url, commitment);
}

/** Throws unless the endpoint reports the Clawd Chain genesis hash. */
export async function assertClawdChain(connection) {
  const genesis = await connection.getGenesisHash();
  if (genesis !== CLAWD_CHAIN.genesisHash) {
    throw new Error(`not Clawd Chain: genesis ${genesis}, expected ${CLAWD_CHAIN.genesisHash}`);
  }
  return genesis;
}

/** Anchor provider on Clawd Chain. `wallet` is any Anchor Wallet. */
export async function clawdProvider(wallet, { url = CLAWD_CHAIN.rpc, verify = true, ...opts } = {}) {
  const { AnchorProvider } = await import('@anchor-lang/core');
  const connection = clawdConnection(url, opts.commitment ?? 'confirmed');
  if (verify) await assertClawdChain(connection);
  return new AnchorProvider(connection, wallet, { commitment: 'confirmed', ...opts });
}

/** PQ key registry record PDA for an Ed25519 authority. */
export function findPqRecordAddress(authority) {
  return PublicKey.findProgramAddressSync(
    [PQ_RECORD_SEED, new PublicKey(authority).toBytes()],
    PQ_REGISTRY_PROGRAM_ID,
  );
}

/** Decodes a 120-byte registry record (see state.rs). */
export function decodePqRecord(data) {
  const b = Uint8Array.from(data);
  const bad = (why) => { throw new Error(`invalid PQ record: ${why}`); };
  if (b.length !== PQ_RECORD_LEN) bad('length');
  if (!PQ_RECORD_DISCRIMINATOR.every((x, i) => b[i] === x)) bad('discriminator');
  if (b[8] !== 1) bad('version');
  const n = b[9];
  if (n < 1 || n > 8) bad('key_count');
  const dv = new DataView(b.buffer, b.byteOffset, b.byteLength);
  const schemes = [];
  for (let i = 0; i < n; i++) schemes.push(dv.getUint16(80 + 2 * i, true));
  return {
    authority: new PublicKey(b.slice(16, 48)),
    commitment: b.slice(48, 80),
    schemes,
    depositLamports: dv.getBigUint64(96, true),
    registeredSlot: dv.getBigUint64(104, true),
    updatedSlot: dv.getBigUint64(112, true),
  };
}

/** Fetches and decodes an authority's record; null if not registered. */
export async function fetchPqRecord(connection, authority) {
  const [address] = findPqRecordAddress(authority);
  const acc = await connection.getAccountInfo(address);
  if (!acc) return null;
  if (!acc.owner.equals(PQ_REGISTRY_PROGRAM_ID)) throw new Error('record not owned by the PQ registry');
  return { address, ...decodePqRecord(acc.data) };
}

export const hasScheme = (record, scheme) => record.schemes.includes(scheme);
