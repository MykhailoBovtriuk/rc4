import {
  type HandshakeState,
  Handshake,
  type Keypair,
  type Transport,
  fingerprint,
  fromBase64Url,
  generateKeypair,
  keypairFromPrivate,
  pairingCode,
  toBase64Url,
} from '@rc4/crypto-ts';
import { type ActionName, type Outgoing, encodeCmd } from '@rc4/proto-ts';
import type { LogLevel } from '../log.ts';
import type { PairingOffer } from '../pairing/parseHash.ts';
import { type Identity, type IdentityStore, idbIdentityStore } from '../storage/identity.ts';

export type ConnState =
  | 'connecting'
  | 'handshaking'
  | 'awaitingApproval'
  | 'connected'
  | 'offline'
  | 'needsPairing'
  | 'wrongComputer'
  | 'rejected';

export interface WebSocketLike {
  binaryType: string;
  onopen: (() => void) | null;
  onmessage: ((ev: { data: unknown }) => void) | null;
  onclose: ((ev: { code: number }) => void) | null;
  onerror: (() => void) | null;
  send(data: Uint8Array): void;
  close(code?: number, reason?: string): void;
}

export interface ConnectionOptions {
  url: string;
  socketFactory?: (url: string) => WebSocketLike;
  identity: Identity | null;
  pairing: PairingOffer | null;
  deviceName: string;
  store?: IdentityStore;
  log?: (level: LogLevel, message: string) => void;
}

export interface Connection {
  readonly state: ConnState;
  readonly code: string | null;
  readonly error: string | null;
  readonly agentName: string | null;
  onState(cb: (s: ConnState) => void): () => void;
  onMessage(cb: (m: Outgoing) => void): () => void;
  send(action: ActionName, args?: object): boolean;
  /** Call when the page becomes visible: reconnects at once instead of waiting for backoff. */
  wake(): void;
  /** Drops a socket that has not opened yet (or a pending retry) and opens a new one now. */
  reconnect(): void;
  close(): void;
}

export const MODE_XX = 0x01;
export const MODE_IK = 0x02;
export const PING_INTERVAL_MS = 10_000;
export const IDLE_TIMEOUT_MS = 25_000;
/** Safari on iOS 18 has been seen to hold a WebSocket about 30 s before its TCP connect. */
export const CONNECT_TIMEOUT_MS = 45_000;
const BACKOFF_MS = [500, 1000, 2000, 5000];

export const TEXT_EXPIRED = 'The code has expired, scan a new QR';
export const TEXT_DECLINED = 'The computer declined the connection';
export const TEXT_TIMEOUT = 'Nobody confirmed the connection on the computer in time';

export function backoffDelay(attempt: number): number {
  return BACKOFF_MS[Math.min(attempt, BACKOFF_MS.length - 1)]!;
}

const enc = new TextEncoder();
const dec = new TextDecoder();

function frame(mode: number, msg: Uint8Array): Uint8Array {
  const out = new Uint8Array(msg.length + 1);
  out[0] = mode;
  out.set(msg, 1);
  return out;
}

function toBytes(data: unknown): Uint8Array | null {
  if (data instanceof ArrayBuffer) return new Uint8Array(data);
  if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  return null;
}

const isPointer = (a: string) => a.startsWith('pointer.');

export function createConnection(opts: ConnectionOptions): Connection {
  const factory = opts.socketFactory ?? ((url: string) => new WebSocket(url) as unknown as WebSocketLike);
  const store = opts.store ?? idbIdentityStore;
  const log = opts.log ?? (() => {});
  const stateListeners = new Set<(s: ConnState) => void>();
  const messageListeners = new Set<(m: Outgoing) => void>();

  let identity = opts.identity;
  let pairing = opts.pairing;
  let state: ConnState = 'connecting';
  let code: string | null = null;
  let error: string | null = null;
  let agentName: string | null = identity?.agentName ?? null;

  let socket: WebSocketLike | null = null;
  let hs: HandshakeState | null = null;
  let mode = MODE_IK;
  let pairingKeys: Keypair | null = null;
  let pendingAgentKey: string | null = null;
  let transport: Transport | null = null;
  let nextId = 1;
  let attempt = 0;
  let stopped = false;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;
  let pingTimer: ReturnType<typeof setInterval> | null = null;
  let idleTimer: ReturnType<typeof setTimeout> | null = null;
  let openTimer: ReturnType<typeof setTimeout> | null = null;

  function setState(s: ConnState) {
    if (s === state) return;
    state = s;
    log('info', `state ${s}`);
    for (const cb of stateListeners) cb(s);
  }

  function clearTimers() {
    if (openTimer) clearTimeout(openTimer);
    openTimer = null;
    if (pingTimer) clearInterval(pingTimer);
    if (idleTimer) clearTimeout(idleTimer);
    pingTimer = null;
    idleTimer = null;
  }

  function resetIdle() {
    if (idleTimer) clearTimeout(idleTimer);
    idleTimer = setTimeout(() => socket?.close(4000, 'idle'), IDLE_TIMEOUT_MS);
  }

  /** Terminal states wait for the user (scan a new QR); nothing reconnects from them. */
  function finish(s: ConnState, message: string | null = null) {
    error = message;
    clearTimers();
    const sock = socket;
    socket = null;
    transport = null;
    hs = null;
    setState(s);
    sock?.close(1000, 'done');
  }

  function sendRaw(bytes: Uint8Array) {
    socket?.send(bytes);
  }

  function sendJson(json: string): boolean {
    if (!transport || !socket) return false;
    sendRaw(transport.encrypt(enc.encode(json)));
    return true;
  }

  function open() {
    if (stopped) return;
    if (!pairing && !identity) {
      setState('needsPairing');
      return;
    }
    code = null;
    error = null;
    transport = null;
    setState('connecting');
    log('info', `open ${opts.url}`);
    const sock = factory(opts.url);
    socket = sock;
    sock.binaryType = 'arraybuffer';
    openTimer = setTimeout(() => {
      if (sock !== socket) return;
      log('warn', `ws did not open in ${CONNECT_TIMEOUT_MS / 1000} s`);
      sock.close(4000, 'open timeout');
      onClose(4000);
    }, CONNECT_TIMEOUT_MS);
    sock.onopen = () => {
      if (sock !== socket) return;
      if (openTimer) clearTimeout(openTimer);
      openTimer = null;
      log('info', 'ws open');
      startHandshake();
    };
    sock.onmessage = (ev) => {
      if (sock !== socket) return;
      const bytes = toBytes(ev.data);
      if (!bytes) {
        sock.close(4400, 'binary frames only');
        return;
      }
      try {
        onFrame(bytes);
      } catch (e) {
        log('error', `bad frame: ${e instanceof Error ? e.message : String(e)}`);
        sock.close(4400, 'bad frame');
      }
    };
    sock.onclose = (ev) => {
      if (sock !== socket) return;
      log(ev.code === 1000 ? 'info' : 'warn', `ws close code=${ev.code}`);
      onClose(ev.code);
    };
    sock.onerror = () => {
      if (sock === socket) log('error', 'ws error');
    };
  }

  function startHandshake() {
    setState('handshaking');
    if (pairing) {
      mode = MODE_XX;
      pairingKeys = generateKeypair();
      hs = Handshake.initiator('XX', pairingKeys);
    } else {
      mode = MODE_IK;
      const keys = keypairFromPrivate(fromBase64Url(identity!.privateKey));
      hs = Handshake.initiator('IK', keys, fromBase64Url(identity!.agentPublicKey));
    }
    sendRaw(frame(mode, hs.write(new Uint8Array())));
  }

  function onFrame(bytes: Uint8Array) {
    resetIdle();
    if (hs) {
      const payload = hs.read(bytes);
      if (mode === MODE_XX) {
        const agentKey = hs.remoteStatic()!;
        if (fingerprint(agentKey) !== pairing!.fingerprint) {
          finish('wrongComputer', 'This is not the right computer');
          return;
        }
        pendingAgentKey = toBase64Url(agentKey);
        const info = JSON.parse(dec.decode(payload)) as { agentName?: unknown };
        if (typeof info.agentName === 'string') agentName = info.agentName;
        sendRaw(hs.write(enc.encode(JSON.stringify({ token: pairing!.token, deviceName: opts.deviceName }))));
      }
      const { transport: t, handshakeHash } = hs.split();
      transport = t;
      hs = null;
      log('info', `handshake done (${mode === MODE_XX ? 'XX' : 'IK'})`);
      if (mode === MODE_XX) {
        code = pairingCode(handshakeHash);
        // The agent stays silent until a person answers (up to 60 s); its own 4408 ends the wait.
        if (idleTimer) clearTimeout(idleTimer);
        idleTimer = null;
        setState('awaitingApproval');
      }
      return;
    }
    if (!transport) return;
    const msg = JSON.parse(dec.decode(transport.decrypt(bytes))) as Outgoing;
    if (msg.type === 'hello') {
      onHello(msg.hostName);
    } else if (msg.type === 'err') {
      log('warn', `agent error ${msg.code}`);
    }
    if (msg.type === 'err' && msg.code === 'PAIRING_EXPIRED') {
      finish('rejected', TEXT_EXPIRED);
      return;
    } else if (msg.type === 'err' && msg.code === 'PAIRING_REJECTED') {
      finish('rejected', TEXT_DECLINED);
      return;
    }
    for (const cb of messageListeners) cb(msg);
  }

  function onHello(hostName: string) {
    if (mode === MODE_XX && pairingKeys && pairing && pendingAgentKey) {
      identity = {
        privateKey: toBase64Url(pairingKeys.privateKey),
        publicKey: toBase64Url(pairingKeys.publicKey),
        agentPublicKey: pendingAgentKey,
        agentFingerprint: pairing.fingerprint,
        agentName: agentName ?? hostName,
      };
      pairing = null;
      pairingKeys = null;
      void store.save(identity);
    }
    agentName = agentName ?? hostName;
    attempt = 0;
    code = null;
    setState('connected');
    clearTimers();
    pingTimer = setInterval(() => sendJson(JSON.stringify({ v: 1, type: 'ping', t: Date.now() })), PING_INTERVAL_MS);
    resetIdle();
  }

  function onClose(closeCode: number) {
    socket = null;
    transport = null;
    hs = null;
    clearTimers();
    if (state === 'rejected' || state === 'wrongComputer') return;
    if (closeCode === 4401) {
      identity = null;
      void store.clear();
      finish('needsPairing');
      return;
    }
    if (closeCode === 4403) {
      finish('rejected', TEXT_EXPIRED);
      return;
    }
    if (closeCode === 4408 && state === 'awaitingApproval') {
      finish('rejected', TEXT_TIMEOUT);
      return;
    }
    setState('offline');
    scheduleRetry();
  }

  function scheduleRetry() {
    if (stopped || retryTimer) return;
    retryTimer = setTimeout(() => {
      retryTimer = null;
      attempt++;
      open();
    }, backoffDelay(attempt));
  }

  open();

  return {
    get state() {
      return state;
    },
    get code() {
      return code;
    },
    get error() {
      return error;
    },
    get agentName() {
      return agentName;
    },
    onState(cb) {
      stateListeners.add(cb);
      return () => stateListeners.delete(cb);
    },
    onMessage(cb) {
      messageListeners.add(cb);
      return () => messageListeners.delete(cb);
    },
    send(action, args) {
      if (state !== 'connected') return false;
      const id = isPointer(action) ? null : nextId++;
      return sendJson(encodeCmd(id, action, args));
    },
    wake() {
      if (state !== 'offline') return;
      if (retryTimer) clearTimeout(retryTimer);
      retryTimer = null;
      open();
    },
    reconnect() {
      if (state !== 'connecting' && state !== 'offline') return;
      if (retryTimer) clearTimeout(retryTimer);
      retryTimer = null;
      const stale = socket;
      socket = null;
      clearTimers();
      stale?.close(4000, 'reconnect');
      log('info', 'reconnect now');
      open();
    },
    close() {
      stopped = true;
      if (retryTimer) clearTimeout(retryTimer);
      retryTimer = null;
      finish('offline');
    },
  };
}
