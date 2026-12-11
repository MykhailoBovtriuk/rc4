import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { Handshake, type Transport, generateKeypair } from '../src/index.ts';
import { HandshakeState, MAX_MESSAGE_BYTES } from '../src/noise.ts';

interface Vector {
  protocol_name: string;
  init_prologue: string;
  init_static: string;
  init_ephemeral: string;
  init_remote_static?: string;
  resp_prologue: string;
  resp_static: string;
  resp_ephemeral: string;
  handshake_hash: string;
  messages: { payload: string; ciphertext: string }[];
}

const file = new URL('../../../proto/vectors/noise/cacophony-subset.json', import.meta.url);
const vectors: Vector[] = JSON.parse(readFileSync(file, 'utf8')).vectors;

const hex = (s: string) => Uint8Array.from(Buffer.from(s, 'hex'));
const toHex = (b: Uint8Array) => Buffer.from(b).toString('hex');
const enc = (s: string) => new TextEncoder().encode(s);

function patternOf(name: string): 'XX' | 'IK' {
  const p = name.split('_')[1];
  if (p !== 'XX' && p !== 'IK') throw new Error(`unexpected pattern ${p}`);
  return p;
}

describe('cacophony vectors', () => {
  it('cover both rc4 patterns', () => {
    const names = vectors.map((v) => v.protocol_name);
    expect(names).toContain('Noise_XX_25519_ChaChaPoly_BLAKE2s');
    expect(names).toContain('Noise_IK_25519_ChaChaPoly_BLAKE2s');
  });

  for (const v of vectors) {
    it(`${v.protocol_name}`, () => {
      const pattern = patternOf(v.protocol_name);
      const init = new HandshakeState(pattern, true, {
        prologue: hex(v.init_prologue),
        staticPrivate: hex(v.init_static),
        ephemeralPrivate: hex(v.init_ephemeral),
        remoteStatic: v.init_remote_static ? hex(v.init_remote_static) : undefined,
      });
      const resp = new HandshakeState(pattern, false, {
        prologue: hex(v.resp_prologue),
        staticPrivate: hex(v.resp_static),
        ephemeralPrivate: hex(v.resp_ephemeral),
      });

      let i = 0;
      while (!(init.isFinished() && resp.isFinished())) {
        const m = v.messages[i]!;
        const [w, r] = i % 2 === 0 ? [init, resp] : [resp, init];
        const ct = w.write(hex(m.payload));
        expect(toHex(ct), `message ${i}`).toBe(m.ciphertext);
        expect(toHex(r.read(ct))).toBe(m.payload);
        i++;
      }

      const a = init.split();
      const b = resp.split();
      expect(toHex(a.handshakeHash)).toBe(v.handshake_hash);
      expect(b.handshakeHash).toEqual(a.handshakeHash);

      for (; i < v.messages.length; i++) {
        const m = v.messages[i]!;
        const [w, r] = i % 2 === 0 ? [a.transport, b.transport] : [b.transport, a.transport];
        const ct = w.encrypt(hex(m.payload));
        expect(toHex(ct), `message ${i}`).toBe(m.ciphertext);
        expect(toHex(r.decrypt(ct))).toBe(m.payload);
      }
    });
  }
});

function xxPair(): [Transport, Transport] {
  const phone = generateKeypair();
  const agent = generateKeypair();
  const i = Handshake.initiator('XX', phone);
  const r = Handshake.responder('XX', agent);
  r.read(i.write(new Uint8Array()));
  expect(new TextDecoder().decode(i.read(r.write(enc('{"agentName":"desk"}'))))).toBe(
    '{"agentName":"desk"}',
  );
  expect(i.remoteStatic()).toEqual(agent.publicKey);
  r.read(i.write(enc('{"token":"t"}')));
  expect(r.remoteStatic()).toEqual(phone.publicKey);
  return [i.split().transport, r.split().transport];
}

describe('handshakes', () => {
  it('XX completes and transport round-trips both ways', () => {
    const [phone, agent] = xxPair();
    expect(agent.decrypt(phone.encrypt(enc('ping')))).toEqual(enc('ping'));
    expect(phone.decrypt(agent.encrypt(enc('pong')))).toEqual(enc('pong'));
  });

  it('IK with the right agent key succeeds', () => {
    const phone = generateKeypair();
    const agent = generateKeypair();
    const i = Handshake.initiator('IK', phone, agent.publicKey);
    const r = Handshake.responder('IK', agent);
    r.read(i.write(new Uint8Array()));
    expect(r.remoteStatic()).toEqual(phone.publicKey);
    i.read(r.write(new Uint8Array()));
    const t1 = i.split().transport;
    const t2 = r.split().transport;
    expect(t2.decrypt(t1.encrypt(enc('x')))).toEqual(enc('x'));
  });

  it('IK with a wrong agent key fails on the responder', () => {
    const phone = generateKeypair();
    const agent = generateKeypair();
    const i = Handshake.initiator('IK', phone, generateKeypair().publicKey);
    const r = Handshake.responder('IK', agent);
    expect(() => r.read(i.write(new Uint8Array()))).toThrow();
  });

  it('IK initiator needs the agent key', () => {
    expect(() => Handshake.initiator('IK', generateKeypair())).toThrow();
  });

  it('split before the handshake finishes throws', () => {
    expect(() => Handshake.initiator('XX', generateKeypair()).split()).toThrow();
  });

  it('tampered message fails to decrypt', () => {
    const [phone, agent] = xxPair();
    const ct = phone.encrypt(enc('volume.step'));
    ct[0]! ^= 1;
    expect(() => agent.decrypt(ct)).toThrow();
  });

  it('replayed message fails to decrypt', () => {
    const [phone, agent] = xxPair();
    const ct = phone.encrypt(enc('volume.step'));
    agent.decrypt(ct);
    expect(() => agent.decrypt(ct)).toThrow();
  });

  it('a failed decrypt does not break the next message', () => {
    const [phone, agent] = xxPair();
    const bad = phone.encrypt(enc('a'));
    bad[0]! ^= 1;
    expect(() => agent.decrypt(bad)).toThrow();
    expect(agent.decrypt(bad.map((b, i) => (i === 0 ? b ^ 1 : b)))).toEqual(enc('a'));
  });

  it('oversized plaintext is refused', () => {
    const [phone] = xxPair();
    expect(() => phone.encrypt(new Uint8Array(MAX_MESSAGE_BYTES + 1))).toThrow(/too large/);
    expect(phone.encrypt(new Uint8Array(MAX_MESSAGE_BYTES))).toHaveLength(MAX_MESSAGE_BYTES + 16);
  });
});
