import { chacha20poly1305 } from '@noble/ciphers/chacha.js';
import { blake2s } from '@noble/hashes/blake2.js';
import { hmac } from '@noble/hashes/hmac.js';

export const HASHLEN = 32;
export const TAGLEN = 16;
const MAX_NONCE = 2n ** 64n - 1n;
export const EMPTY = new Uint8Array(0);

export function concat(...parts: Uint8Array[]): Uint8Array {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let o = 0;
  for (const p of parts) {
    out.set(p, o);
    o += p.length;
  }
  return out;
}

function hkdf(ck: Uint8Array, ikm: Uint8Array): [Uint8Array, Uint8Array] {
  const temp = hmac(blake2s, ck, ikm);
  const out1 = hmac(blake2s, temp, Uint8Array.of(1));
  const out2 = hmac(blake2s, temp, concat(out1, Uint8Array.of(2)));
  return [out1, out2];
}

export class CipherState {
  #k: Uint8Array | null = null;
  #n = 0n;

  constructor(k?: Uint8Array) {
    if (k) this.#k = k;
  }

  hasKey(): boolean {
    return this.#k !== null;
  }

  #nonce(): Uint8Array {
    if (this.#n >= MAX_NONCE) throw new Error('nonce exhausted');
    const nonce = new Uint8Array(12);
    new DataView(nonce.buffer).setBigUint64(4, this.#n, true);
    return nonce;
  }

  encrypt(ad: Uint8Array, plaintext: Uint8Array): Uint8Array {
    if (!this.#k) return plaintext;
    const ct = chacha20poly1305(this.#k, this.#nonce(), ad).encrypt(plaintext);
    this.#n++;
    return ct;
  }

  decrypt(ad: Uint8Array, ciphertext: Uint8Array): Uint8Array {
    if (!this.#k) return ciphertext;
    const pt = chacha20poly1305(this.#k, this.#nonce(), ad).decrypt(ciphertext);
    this.#n++;
    return pt;
  }
}

export class SymmetricState {
  #ck: Uint8Array;
  #h: Uint8Array;
  #cipher = new CipherState();

  constructor(protocolName: string) {
    const name = new TextEncoder().encode(protocolName);
    this.#h = name.length <= HASHLEN ? concat(name, new Uint8Array(HASHLEN - name.length)) : blake2s(name);
    this.#ck = this.#h;
  }

  hasKey(): boolean {
    return this.#cipher.hasKey();
  }

  get h(): Uint8Array {
    return this.#h;
  }

  mixKey(ikm: Uint8Array): void {
    const [ck, k] = hkdf(this.#ck, ikm);
    this.#ck = ck;
    this.#cipher = new CipherState(k);
  }

  mixHash(data: Uint8Array): void {
    this.#h = blake2s(concat(this.#h, data));
  }

  encryptAndHash(plaintext: Uint8Array): Uint8Array {
    const ct = this.#cipher.encrypt(this.#h, plaintext);
    this.mixHash(ct);
    return ct;
  }

  decryptAndHash(ciphertext: Uint8Array): Uint8Array {
    const pt = this.#cipher.decrypt(this.#h, ciphertext);
    this.mixHash(ciphertext);
    return pt;
  }

  split(): [CipherState, CipherState] {
    const [k1, k2] = hkdf(this.#ck, EMPTY);
    return [new CipherState(k1), new CipherState(k2)];
  }
}
