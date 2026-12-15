import { x25519 } from '@noble/curves/ed25519.js';
import { blake2s } from '@noble/hashes/blake2.js';
import { toBase64Url } from './base64url.ts';

export interface Keypair {
  publicKey: Uint8Array;
  privateKey: Uint8Array;
}

const FINGERPRINT_BYTES = 10;

export function generateKeypair(): Keypair {
  const privateKey = x25519.utils.randomSecretKey();
  return { privateKey, publicKey: x25519.getPublicKey(privateKey) };
}

export function keypairFromPrivate(privateKey: Uint8Array): Keypair {
  return { privateKey, publicKey: x25519.getPublicKey(privateKey) };
}

export function fingerprint(publicKey: Uint8Array): string {
  return toBase64Url(blake2s(publicKey).subarray(0, FINGERPRINT_BYTES));
}
