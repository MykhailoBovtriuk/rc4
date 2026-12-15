import { blake2s } from '@noble/hashes/blake2.js';

const DOMAIN = new TextEncoder().encode('rc4-pairing-code-v1');

export function pairingCode(handshakeHash: Uint8Array): string {
  const input = new Uint8Array(handshakeHash.length + DOMAIN.length);
  input.set(handshakeHash);
  input.set(DOMAIN, handshakeHash.length);
  const d = blake2s(input);
  const n = new DataView(d.buffer, d.byteOffset, 4).getUint32(0, false) % 10_000;
  return n.toString().padStart(4, '0');
}
