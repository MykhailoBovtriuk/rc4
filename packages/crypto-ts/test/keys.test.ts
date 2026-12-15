import { describe, expect, it } from 'vitest';
import { fingerprint, fromBase64Url, generateKeypair, pairingCode, toBase64Url } from '../src/index.ts';

describe('keys', () => {
  it('fingerprint of the zero key matches the Rust implementation', () => {
    expect(fingerprint(new Uint8Array(32))).toBe('MgteqZ5lO8K1kw');
  });

  it('pairing code of the zero hash matches the Rust implementation', () => {
    expect(pairingCode(new Uint8Array(32))).toBe('1626');
  });

  it('generates distinct 32-byte keypairs', () => {
    const a = generateKeypair();
    const b = generateKeypair();
    expect(a.publicKey).toHaveLength(32);
    expect(a.privateKey).toHaveLength(32);
    expect(a.publicKey).not.toEqual(b.publicKey);
  });

  it('base64url round-trips without padding', () => {
    const bytes = Uint8Array.from({ length: 16 }, (_, i) => i * 17);
    const text = toBase64Url(bytes);
    expect(text).toHaveLength(22);
    expect(text).toMatch(/^[A-Za-z0-9_-]+$/);
    expect(fromBase64Url(text)).toEqual(bytes);
  });

  it('rejects malformed base64url', () => {
    expect(() => fromBase64Url('a+b/')).toThrow();
  });
});
