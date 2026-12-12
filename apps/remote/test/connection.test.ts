import {
  type HandshakeState,
  Handshake,
  type Keypair,
  type Transport,
  fingerprint,
  generateKeypair,
  pairingCode,
  toBase64Url,
} from '@rc4/crypto-ts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Identity, IdentityStore } from '../src/lib/storage/identity.ts';
import {
  type ConnState,
  type WebSocketLike,
  CONNECT_TIMEOUT_MS,
  backoffDelay,
  createConnection,
} from '../src/lib/transport/connection.ts';

const dec = new TextDecoder();
const enc = new TextEncoder();

class FakeSocket implements WebSocketLike {
  binaryType = 'blob';
  onopen: (() => void) | null = null;
  onmessage: ((ev: { data: unknown }) => void) | null = null;
  onclose: ((ev: { code: number }) => void) | null = null;
  onerror: (() => void) | null = null;
  sent: Uint8Array[] = [];
  closed: number | null = null;
  constructor(readonly url: string) {}
  send(data: Uint8Array) {
    this.sent.push(data);
  }
  close(code = 1000) {
    this.closed = code;
  }
  deliver(bytes: Uint8Array) {
    this.onmessage?.({ data: bytes.slice().buffer });
  }
  drop(code: number) {
    this.onclose?.({ code });
  }
}

/** Plays the agent side with the same Noise code the agent uses in Rust. */
class FakeAgent {
  keys: Keypair = generateKeypair();
  hs: HandshakeState | null = null;
  t: Transport | null = null;
  hash: Uint8Array | null = null;
  received: unknown[] = [];

  accept(socket: FakeSocket, opts: { approve?: boolean } = {}) {
    const first = socket.sent.shift()!;
    const mode = first[0];
    this.hs = Handshake.responder(mode === 1 ? 'XX' : 'IK', this.keys);
    this.hs.read(first.subarray(1));
    if (mode === 1) {
      socket.deliver(this.hs.write(enc.encode('{"agentName":"desk","os":"macos"}')));
      const msg3 = socket.sent.shift();
      if (!msg3) return;
      this.received.push(JSON.parse(dec.decode(this.hs.read(msg3))));
    } else {
      socket.deliver(this.hs.write(new Uint8Array()));
    }
    const { transport, handshakeHash } = this.hs.split();
    this.t = transport;
    this.hash = handshakeHash;
    if (opts.approve !== false) this.sendJson(socket, { v: 1, type: 'hello', agentVersion: '0.0.1', os: 'macos', hostName: 'desk', capabilities: ['volume.step'] });
  }

  sendJson(socket: FakeSocket, msg: object) {
    socket.deliver(this.t!.encrypt(enc.encode(JSON.stringify(msg))));
  }

  readJson(socket: FakeSocket): unknown {
    return JSON.parse(dec.decode(this.t!.decrypt(socket.sent.shift()!)));
  }
}

function memoryStore() {
  const store = {
    saved: null as Identity | null,
    cleared: 0,
    save: vi.fn(async (i: Identity) => {
      store.saved = i;
    }),
    clear: vi.fn(async () => {
      store.saved = null;
      store.cleared++;
    }),
  };
  return store satisfies IdentityStore;
}

function setup(opts: { identity?: Identity | null; pairing?: { token: string; fingerprint: string } | null }) {
  const sockets: FakeSocket[] = [];
  const logs: string[] = [];
  const store = memoryStore();
  const conn = createConnection({
    url: 'ws://desk:47800/ws',
    socketFactory: (url) => {
      const s = new FakeSocket(url);
      sockets.push(s);
      return s;
    },
    identity: opts.identity ?? null,
    pairing: opts.pairing ?? null,
    deviceName: 'iPhone',
    store,
    log: (level, message) => logs.push(`${level} ${message}`),
  });
  const states: ConnState[] = [];
  conn.onState((s) => states.push(s));
  return { conn, sockets, store, states, logs, last: () => sockets[sockets.length - 1]! };
}

const TOKEN = toBase64Url(new Uint8Array(16).fill(9));

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe('backoff', () => {
  it('grows 500, 1000, 2000 and caps at 5000', () => {
    expect([0, 1, 2, 3, 4, 10].map(backoffDelay)).toEqual([500, 1000, 2000, 5000, 5000, 5000]);
  });
});

describe('pairing over XX', () => {
  it('shows the code, then connects on hello and saves the identity', async () => {
    const agent = new FakeAgent();
    const { conn, last, store, states } = setup({
      pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) },
    });
    last().onopen?.();
    expect(last().binaryType).toBe('arraybuffer');
    expect(conn.state).toBe('handshaking');

    agent.accept(last(), { approve: false });
    expect(agent.received).toEqual([{ token: TOKEN, deviceName: 'iPhone' }]);
    expect(conn.state).toBe('awaitingApproval');
    expect(conn.code).toBe(pairingCode(agent.hash!));
    expect(conn.code).toMatch(/^\d{4}$/);

    agent.sendJson(last(), { v: 1, type: 'hello', agentVersion: '0.0.1', os: 'macos', hostName: 'desk', capabilities: [] });
    expect(conn.state).toBe('connected');
    expect(states).toEqual(['handshaking', 'awaitingApproval', 'connected']);
    await vi.runAllTicks();
    expect(store.saved?.agentPublicKey).toBe(toBase64Url(agent.keys.publicKey));
    expect(store.saved?.agentName).toBe('desk');
  });

  it('stops before sending the token when the fingerprint does not match', () => {
    const agent = new FakeAgent();
    const { conn, last, sockets } = setup({
      pairing: { token: TOKEN, fingerprint: fingerprint(generateKeypair().publicKey) },
    });
    last().onopen?.();
    agent.accept(last());
    expect(agent.received).toEqual([]);
    expect(conn.state).toBe('wrongComputer');
    expect(last().closed).not.toBeNull();
    vi.advanceTimersByTime(60_000);
    expect(sockets).toHaveLength(1);
  });

  it.each([
    ['PAIRING_EXPIRED', 'The code has expired, scan a new QR'],
    ['PAIRING_REJECTED', 'The computer declined the connection'],
  ])('%s ends in rejected with a message and no retry', (code, text) => {
    const agent = new FakeAgent();
    const { conn, last, sockets } = setup({
      pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) },
    });
    last().onopen?.();
    agent.accept(last(), { approve: false });
    agent.sendJson(last(), { v: 1, type: 'err', id: null, code, message: 'x' });
    last().drop(4403);
    expect(conn.state).toBe('rejected');
    expect(conn.error).toBe(text);
    vi.advanceTimersByTime(60_000);
    expect(sockets).toHaveLength(1);
  });

  it('a bare 4403 close reads as an expired code', () => {
    const agent = new FakeAgent();
    const { conn, last } = setup({ pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) } });
    last().onopen?.();
    last().drop(4403);
    expect(conn.state).toBe('rejected');
    expect(conn.error).toBe('The code has expired, scan a new QR');
  });
});

function identityFor(agent: FakeAgent): Identity {
  const me = generateKeypair();
  return {
    privateKey: toBase64Url(me.privateKey),
    publicKey: toBase64Url(me.publicKey),
    agentPublicKey: toBase64Url(agent.keys.publicKey),
    agentFingerprint: fingerprint(agent.keys.publicKey),
    agentName: 'desk',
  };
}

describe('known phone over IK', () => {
  it('connects without a code', () => {
    const agent = new FakeAgent();
    const { conn, last } = setup({ identity: identityFor(agent) });
    last().onopen?.();
    expect(last().sent[0]![0]).toBe(2);
    agent.accept(last());
    expect(conn.state).toBe('connected');
    expect(conn.code).toBeNull();
  });

  it('4401 clears the identity and asks for the QR without reconnecting', async () => {
    const agent = new FakeAgent();
    const { conn, last, store, sockets } = setup({ identity: identityFor(agent) });
    last().onopen?.();
    last().drop(4401);
    expect(conn.state).toBe('needsPairing');
    await vi.runAllTicks();
    expect(store.cleared).toBe(1);
    vi.advanceTimersByTime(60_000);
    expect(sockets).toHaveLength(1);
  });

  it('no identity and no QR means needsPairing straight away', () => {
    const { conn, sockets } = setup({});
    expect(conn.state).toBe('needsPairing');
    expect(sockets).toHaveLength(0);
  });
});

describe('connected session', () => {
  function connected() {
    const agent = new FakeAgent();
    const env = setup({ identity: identityFor(agent) });
    env.last().onopen?.();
    agent.accept(env.last());
    return { agent, ...env };
  }

  it('sends commands encrypted, with ids, and hands messages to listeners', () => {
    const { conn, last, agent } = connected();
    const seen: unknown[] = [];
    conn.onMessage((m) => seen.push(m));
    expect(conn.send('volume.step', { delta: 0.05 })).toBe(true);
    expect(agent.readJson(last())).toEqual({ v: 1, type: 'cmd', id: 1, action: 'volume.step', args: { delta: 0.05 } });
    expect(conn.send('pointer.move', { dx: 1, dy: 1 })).toBe(true);
    expect(agent.readJson(last())).toEqual({ v: 1, type: 'cmd', action: 'pointer.move', args: { dx: 1, dy: 1 } });
    agent.sendJson(last(), { v: 1, type: 'ack', id: 1 });
    expect(seen).toEqual([{ v: 1, type: 'ack', id: 1 }]);
  });

  it('pings every 10 s', () => {
    const { last, agent } = connected();
    vi.advanceTimersByTime(10_000);
    expect(agent.readJson(last())).toMatchObject({ v: 1, type: 'ping' });
  });

  it('drops the link after 25 s of silence and reconnects with backoff', () => {
    const { conn, last, sockets } = connected();
    vi.advanceTimersByTime(25_000);
    expect(last().closed).not.toBeNull();
    last().drop(1006);
    expect(conn.state).toBe('offline');
    expect(conn.send('volume.step', { delta: 0.05 })).toBe(false);
    expect(sockets).toHaveLength(1);
    vi.advanceTimersByTime(499);
    expect(sockets).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(sockets).toHaveLength(2);
    expect(conn.state).toBe('connecting');
  });

  it('reconnects at once when the page becomes visible', () => {
    const { conn, last, sockets } = connected();
    last().drop(1006);
    expect(conn.state).toBe('offline');
    conn.wake();
    expect(sockets).toHaveLength(2);
  });

  it('does not queue commands while offline', () => {
    const { conn, last, agent, sockets } = connected();
    last().drop(1006);
    expect(conn.send('volume.step', { delta: 0.05 })).toBe(false);
    vi.advanceTimersByTime(500);
    const next = sockets[1]!;
    next.onopen?.();
    agent.accept(next);
    expect(next.sent).toHaveLength(0);
  });

  it('close() stops reconnecting', () => {
    const { conn, last, sockets } = connected();
    conn.close();
    last().drop(1000);
    vi.advanceTimersByTime(60_000);
    expect(sockets).toHaveLength(1);
  });
});

describe('diagnostics', () => {
  it('logs the socket lifecycle', () => {
    const agent = new FakeAgent();
    const { last, logs } = setup({ pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) } });
    last().onopen?.();
    last().drop(1006);
    expect(logs).toContain('info open ws://desk:47800/ws');
    expect(logs).toContain('info ws open');
    expect(logs).toContain('warn ws close code=1006');
    expect(logs).toContain('info state offline');
  });

  it('gives up on a socket that never opens and retries', () => {
    const agent = new FakeAgent();
    const { sockets, logs, conn } = setup({ pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) } });
    vi.advanceTimersByTime(CONNECT_TIMEOUT_MS);
    expect(sockets[0]!.closed).not.toBeNull();
    expect(conn.state).toBe('offline');
    expect(logs).toContain(`warn ws did not open in ${CONNECT_TIMEOUT_MS / 1000} s`);
    vi.advanceTimersByTime(backoffDelay(0));
    expect(sockets).toHaveLength(2);
  });
});

describe('approval wait', () => {
  it('keeps the socket open while the computer has not answered yet', () => {
    const agent = new FakeAgent();
    const { conn, last } = setup({ pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) } });
    last().onopen?.();
    agent.accept(last(), { approve: false });
    expect(conn.state).toBe('awaitingApproval');
    vi.advanceTimersByTime(59_000);
    expect(last().closed).toBeNull();
    expect(conn.state).toBe('awaitingApproval');
  });
});

describe('reconnect now', () => {
  it('replaces a socket that is still connecting', () => {
    const agent = new FakeAgent();
    const { sockets, conn } = setup({ pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) } });
    conn.reconnect();
    expect(sockets[0]!.closed).not.toBeNull();
    expect(sockets).toHaveLength(2);
    expect(conn.state).toBe('connecting');
  });

  it('leaves an open socket alone', () => {
    const agent = new FakeAgent();
    const { sockets, conn, last } = setup({ pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) } });
    last().onopen?.();
    conn.reconnect();
    expect(sockets).toHaveLength(1);
  });
});

describe('forget', () => {
  it('sends session.forget, clears the identity and does not reconnect', async () => {
    const agent = new FakeAgent();
    const { conn, last, store, sockets } = setup({
      pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) },
    });
    last().onopen?.();
    agent.accept(last());
    expect(conn.state).toBe('connected');
    await vi.runAllTicks();
    const socket = last();
    conn.forget();
    expect(agent.readJson(socket)).toMatchObject({ type: 'cmd', action: 'session.forget' });
    await vi.runAllTicks();
    expect(store.cleared).toBe(1);
    expect(conn.state).toBe('needsPairing');
    expect(socket.closed).not.toBeNull();
    vi.advanceTimersByTime(60_000);
    expect(sockets).toHaveLength(1);
  });
});

describe('confirmCode', () => {
  it('sends the code typed on the phone only when it matches this handshake', async () => {
    const agent = new FakeAgent();
    const { conn, last } = setup({ pairing: { token: TOKEN, fingerprint: fingerprint(agent.keys.publicKey) } });
    last().onopen?.();
    agent.accept(last(), { approve: false });
    expect(conn.state).toBe('awaitingApproval');
    const code = pairingCode(agent.hash!);
    const wrong = code === '0000' ? '1111' : '0000';
    expect(conn.confirmCode(wrong)).toBe(false);
    expect(last().sent).toEqual([]);
    expect(conn.confirmCode(` ${code} `)).toBe(true);
    expect(agent.readJson(last())).toEqual({ code });
  });
});
