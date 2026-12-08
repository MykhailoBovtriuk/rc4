import { chacha20poly1305 } from '@noble/ciphers/chacha.js';
import { x25519 } from '@noble/curves/ed25519.js';
import { blake2s } from '@noble/hashes/blake2.js';
import { hmac } from '@noble/hashes/hmac.js';
import { type Keypair, generateKeypair, keypairFromPrivate } from './keys.ts';

export type Pattern = 'XX' | 'IK';

/** Same limit as `rc4_proto::MAX_MESSAGE_BYTES`. */
export const MAX_MESSAGE_BYTES = 60_000;
export const PROLOGUE = new TextEncoder().encode('rc4/1');

const HASHLEN = 32;
const DHLEN = 32;
const TAGLEN = 16;
const MAX_NONCE = 2n ** 64n - 1n;
const EMPTY = new Uint8Array(0);

type Token = 'e' | 's' | 'ee' | 'es' | 'se' | 'ss';

const PATTERNS: Record<Pattern, { preResponderStatic: boolean; messages: Token[][] }> = {
  XX: { preResponderStatic: false, messages: [['e'], ['e', 'ee', 's', 'es'], ['s', 'se']] },
  IK: { preResponderStatic: true, messages: [['e', 'es', 's', 'ss'], ['e', 'ee', 'se']] },
};

function concat(...parts: Uint8Array[]): Uint8Array {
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

class CipherState {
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

class SymmetricState {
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

export class Transport {
  #send: CipherState;
  #recv: CipherState;

  constructor(send: CipherState, recv: CipherState) {
    this.#send = send;
    this.#recv = recv;
  }

  encrypt(plaintext: Uint8Array): Uint8Array {
    if (plaintext.length > MAX_MESSAGE_BYTES) throw new Error('message too large');
    return this.#send.encrypt(EMPTY, plaintext);
  }

  decrypt(ciphertext: Uint8Array): Uint8Array {
    return this.#recv.decrypt(EMPTY, ciphertext);
  }
}

export interface HandshakeOptions {
  prologue: Uint8Array;
  staticPrivate: Uint8Array;
  remoteStatic?: Uint8Array | undefined;
  /** Test vectors only: a fixed ephemeral key breaks forward secrecy. */
  ephemeralPrivate?: Uint8Array | undefined;
}

export class HandshakeState {
  readonly #initiator: boolean;
  readonly #messages: Token[][];
  readonly #ss: SymmetricState;
  readonly #s: Keypair;
  #e: Keypair | null = null;
  #rs: Uint8Array | null;
  #re: Uint8Array | null = null;
  readonly #fixedEphemeral: Uint8Array | undefined;
  #index = 0;

  constructor(pattern: Pattern, initiator: boolean, opts: HandshakeOptions) {
    const spec = PATTERNS[pattern];
    this.#initiator = initiator;
    this.#messages = spec.messages;
    this.#s = keypairFromPrivate(opts.staticPrivate);
    this.#rs = opts.remoteStatic ?? null;
    this.#fixedEphemeral = opts.ephemeralPrivate;
    if (spec.preResponderStatic && initiator && !this.#rs) {
      throw new Error(`${pattern} needs the responder's static key`);
    }
    this.#ss = new SymmetricState(`Noise_${pattern}_25519_ChaChaPoly_BLAKE2s`);
    this.#ss.mixHash(opts.prologue);
    if (spec.preResponderStatic) this.#ss.mixHash(initiator ? this.#rs! : this.#s.publicKey);
  }

  isFinished(): boolean {
    return this.#index >= this.#messages.length;
  }

  remoteStatic(): Uint8Array | null {
    return this.#rs;
  }

  #myTurn(): boolean {
    return this.#index % 2 === (this.#initiator ? 0 : 1);
  }

  #dh(local: Keypair | null, remote: Uint8Array | null): void {
    if (!local || !remote) throw new Error('handshake key missing');
    this.#ss.mixKey(x25519.getSharedSecret(local.privateKey, remote));
  }

  #mix(token: 'ee' | 'es' | 'se' | 'ss'): void {
    const i = this.#initiator;
    switch (token) {
      case 'ee':
        return this.#dh(this.#e, this.#re);
      case 'es':
        return i ? this.#dh(this.#e, this.#rs) : this.#dh(this.#s, this.#re);
      case 'se':
        return i ? this.#dh(this.#s, this.#re) : this.#dh(this.#e, this.#rs);
      case 'ss':
        return this.#dh(this.#s, this.#rs);
    }
  }

  write(payload: Uint8Array): Uint8Array {
    if (this.isFinished() || !this.#myTurn()) throw new Error('not our turn to write');
    const parts: Uint8Array[] = [];
    for (const token of this.#messages[this.#index]!) {
      if (token === 'e') {
        this.#e = this.#fixedEphemeral ? keypairFromPrivate(this.#fixedEphemeral) : generateKeypair();
        parts.push(this.#e.publicKey);
        this.#ss.mixHash(this.#e.publicKey);
      } else if (token === 's') {
        parts.push(this.#ss.encryptAndHash(this.#s.publicKey));
      } else {
        this.#mix(token);
      }
    }
    parts.push(this.#ss.encryptAndHash(payload));
    this.#index++;
    return concat(...parts);
  }

  read(message: Uint8Array): Uint8Array {
    if (this.isFinished() || this.#myTurn()) throw new Error('not our turn to read');
    let rest = message;
    const take = (n: number) => {
      if (rest.length < n) throw new Error('handshake message too short');
      const out = rest.subarray(0, n);
      rest = rest.subarray(n);
      return out;
    };
    for (const token of this.#messages[this.#index]!) {
      if (token === 'e') {
        this.#re = take(DHLEN).slice();
        this.#ss.mixHash(this.#re);
      } else if (token === 's') {
        const len = this.#ss.hasKey() ? DHLEN + TAGLEN : DHLEN;
        this.#rs = this.#ss.decryptAndHash(take(len));
      } else {
        this.#mix(token);
      }
    }
    const payload = this.#ss.decryptAndHash(rest);
    this.#index++;
    return payload;
  }

  split(): { transport: Transport; handshakeHash: Uint8Array } {
    if (!this.isFinished()) throw new Error('handshake is not finished');
    const [c1, c2] = this.#ss.split();
    const transport = this.#initiator ? new Transport(c1, c2) : new Transport(c2, c1);
    return { transport, handshakeHash: this.#ss.h };
  }
}

export const Handshake = {
  initiator(pattern: Pattern, s: Keypair, remoteStatic?: Uint8Array): HandshakeState {
    return new HandshakeState(pattern, true, {
      prologue: PROLOGUE,
      staticPrivate: s.privateKey,
      remoteStatic,
    });
  },
  responder(pattern: Pattern, s: Keypair): HandshakeState {
    return new HandshakeState(pattern, false, { prologue: PROLOGUE, staticPrivate: s.privateKey });
  },
};
