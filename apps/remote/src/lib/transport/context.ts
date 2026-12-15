import type { HandshakeState, Keypair, Transport } from '@rc4/crypto-ts';
import type { Outgoing } from '@rc4/proto-ts';
import type { LogLevel } from '../log.ts';
import type { PairingOffer } from '../pairing/parseHash.ts';
import { type Identity, type IdentityStore, idbIdentityStore } from '../storage/identity.ts';
import { type ConnState, type ConnectionOptions, IDLE_TIMEOUT_MS, MODE_IK, type WebSocketLike } from './types.ts';

type Timer = ReturnType<typeof setTimeout>;

export interface ConnCtx {
  readonly url: string;
  readonly deviceName: string;
  readonly factory: (url: string) => WebSocketLike;
  readonly store: IdentityStore;
  readonly log: (level: LogLevel, message: string) => void;
  readonly stateListeners: Set<(s: ConnState) => void>;
  readonly messageListeners: Set<(m: Outgoing) => void>;
  identity: Identity | null;
  pairing: PairingOffer | null;
  state: ConnState;
  code: string | null;
  error: string | null;
  agentName: string | null;
  socket: WebSocketLike | null;
  hs: HandshakeState | null;
  mode: number;
  pairingKeys: Keypair | null;
  pendingAgentKey: string | null;
  transport: Transport | null;
  nextId: number;
  attempt: number;
  stopped: boolean;
  retryTimer: Timer | null;
  pingTimer: ReturnType<typeof setInterval> | null;
  idleTimer: Timer | null;
  openTimer: Timer | null;
}

export function createCtx(opts: ConnectionOptions): ConnCtx {
  return {
    url: opts.url,
    deviceName: opts.deviceName,
    factory: opts.socketFactory ?? ((url: string) => new WebSocket(url) as unknown as WebSocketLike),
    store: opts.store ?? idbIdentityStore,
    log: opts.log ?? (() => {}),
    stateListeners: new Set(),
    messageListeners: new Set(),
    identity: opts.identity,
    pairing: opts.pairing,
    state: 'connecting',
    code: null,
    error: null,
    agentName: opts.identity?.agentName ?? null,
    socket: null,
    hs: null,
    mode: MODE_IK,
    pairingKeys: null,
    pendingAgentKey: null,
    transport: null,
    nextId: 1,
    attempt: 0,
    stopped: false,
    retryTimer: null,
    pingTimer: null,
    idleTimer: null,
    openTimer: null,
  };
}

export function setState(ctx: ConnCtx, s: ConnState) {
  if (s === ctx.state) return;
  ctx.state = s;
  ctx.log('info', `state ${s}`);
  for (const cb of ctx.stateListeners) cb(s);
}

export function clearTimers(ctx: ConnCtx) {
  if (ctx.openTimer) clearTimeout(ctx.openTimer);
  if (ctx.pingTimer) clearInterval(ctx.pingTimer);
  if (ctx.idleTimer) clearTimeout(ctx.idleTimer);
  ctx.openTimer = null;
  ctx.pingTimer = null;
  ctx.idleTimer = null;
}

export function clearRetry(ctx: ConnCtx) {
  if (ctx.retryTimer) clearTimeout(ctx.retryTimer);
  ctx.retryTimer = null;
}

export function resetIdle(ctx: ConnCtx) {
  if (ctx.idleTimer) clearTimeout(ctx.idleTimer);
  ctx.idleTimer = setTimeout(() => ctx.socket?.close(4000, 'idle'), IDLE_TIMEOUT_MS);
}

/** Terminal states wait for the user (scan a new QR); nothing reconnects from them. */
export function finish(ctx: ConnCtx, s: ConnState, message: string | null = null) {
  ctx.error = message;
  clearTimers(ctx);
  const sock = ctx.socket;
  ctx.socket = null;
  ctx.transport = null;
  ctx.hs = null;
  setState(ctx, s);
  sock?.close(1000, 'done');
}

const enc = new TextEncoder();

export function sendRaw(ctx: ConnCtx, bytes: Uint8Array) {
  ctx.socket?.send(bytes);
}

export function sendJson(ctx: ConnCtx, json: string): boolean {
  if (!ctx.transport || !ctx.socket) return false;
  sendRaw(ctx, ctx.transport.encrypt(enc.encode(json)));
  return true;
}
