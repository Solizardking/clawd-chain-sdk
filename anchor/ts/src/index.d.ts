import type { Connection, PublicKey, PublicKeyInitData, Commitment } from '@solana/web3.js';
import type { AnchorProvider, Wallet } from '@anchor-lang/core';

export declare const CLAWD_CHAIN: Readonly<{
  name: string; validator: string; genesisHash: string; shredVersion: number; featureSet: number;
  rpc: string; explorer: string; faucet: string; api: string; mcp: string;
  token: { symbol: 'CLAWD'; decimals: 9 };
}>;
export declare const PQ_REGISTRY_PROGRAM_ID: PublicKey;
export declare const PQ_RECORD_SEED: Uint8Array;
export declare const PQ_RECORD_LEN: 120;
export declare const PQ_RECORD_DISCRIMINATOR: Uint8Array;
export declare const PQ_SCHEMES: Readonly<{
  FN_DSA_512: 1; FN_DSA_1024: 2; SLH_DSA_SHA2_128S: 16; SLH_DSA_SHAKE_128S: 17; ML_DSA_44: 32;
}>;
export interface PqRecord {
  authority: PublicKey; commitment: Uint8Array; schemes: number[];
  depositLamports: bigint; registeredSlot: bigint; updatedSlot: bigint;
}
export declare function clawdConnection(url?: string, commitment?: Commitment): Connection;
export declare function assertClawdChain(connection: Connection): Promise<string>;
export declare function clawdProvider(
  wallet: Wallet,
  opts?: { url?: string; verify?: boolean; commitment?: Commitment; [k: string]: unknown },
): Promise<AnchorProvider>;
export declare function findPqRecordAddress(authority: PublicKeyInitData): [PublicKey, number];
export declare function decodePqRecord(data: Uint8Array): PqRecord;
export declare function fetchPqRecord(
  connection: Connection, authority: PublicKeyInitData,
): Promise<(PqRecord & { address: PublicKey }) | null>;
export declare function hasScheme(record: PqRecord, scheme: number): boolean;
