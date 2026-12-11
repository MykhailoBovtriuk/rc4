import { x25519 } from '@noble/curves/ed25519.js';
import { type Keypair, generateKeypair, keypairFromPrivate } from './keys.ts';
import { CipherState, EMPTY, SymmetricState, TAGLEN, concat } from './symmetric.ts';

export type Pattern = 'XX' | 'IK';

/** Same limit as `rc4_proto::MAX_MESSAGE_BYTES`. */
export const MAX_MESSAGE_BYTES = 60_000;
export const PROLOGUE = new TextEncoder().encode('rc4/1');

const DHLEN = 32;

type Token = 'e' | 's' | 'ee' | 'es' | 'se' | 'ss';

const PATTERNS: Record<Pattern, { preResponderStatic: boolean; messages: Token[][] }> = {
  XX: { preResponderStatic: false, messages: [['e'], ['e', 'ee', 's', 'es'], ['s', 'se']] },
  IK: { preResponderStatic: true, messages: [['e', 'es', 's', 'ss'], ['e', 'ee', 'se']] },
};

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
