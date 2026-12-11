import {
  Handshake,
  type HandshakeState,
  fingerprint,
  fromBase64Url,
  generateKeypair,
  keypairFromPrivate,
  pairingCode,
  toBase64Url,
} from '@rc4/crypto-ts';
import type { Outgoing } from '@rc4/proto-ts';
import { type ConnCtx, clearTimers, finish, resetIdle, sendJson, sendRaw, setState } from './context.ts';
import { MODE_IK, MODE_XX, PING_INTERVAL_MS, TEXT_DECLINED, TEXT_EXPIRED } from './types.ts';

const enc = new TextEncoder();
const dec = new TextDecoder();

function frame(mode: number, msg: Uint8Array): Uint8Array {
  const out = new Uint8Array(msg.length + 1);
  out[0] = mode;
  out.set(msg, 1);
  return out;
}

export function startHandshake(ctx: ConnCtx) {
  setState(ctx, 'handshaking');
  if (ctx.pairing) {
    ctx.mode = MODE_XX;
    ctx.pairingKeys = generateKeypair();
    ctx.hs = Handshake.initiator('XX', ctx.pairingKeys);
  } else {
    ctx.mode = MODE_IK;
    const keys = keypairFromPrivate(fromBase64Url(ctx.identity!.privateKey));
    ctx.hs = Handshake.initiator('IK', keys, fromBase64Url(ctx.identity!.agentPublicKey));
  }
  sendRaw(ctx, frame(ctx.mode, ctx.hs.write(new Uint8Array())));
}

export function onFrame(ctx: ConnCtx, bytes: Uint8Array) {
  resetIdle(ctx);
  if (ctx.hs) {
    onHandshakeFrame(ctx, ctx.hs, bytes);
    return;
  }
  if (!ctx.transport) return;
  const msg = JSON.parse(dec.decode(ctx.transport.decrypt(bytes))) as Outgoing;
  if (msg.type === 'hello') onHello(ctx, msg.hostName);
  if (msg.type === 'err') {
    ctx.log('warn', `agent error ${msg.code}`);
    if (msg.code === 'PAIRING_EXPIRED') return finish(ctx, 'rejected', TEXT_EXPIRED);
    if (msg.code === 'PAIRING_REJECTED') return finish(ctx, 'rejected', TEXT_DECLINED);
  }
  for (const cb of ctx.messageListeners) cb(msg);
}

function onHandshakeFrame(ctx: ConnCtx, hs: HandshakeState, bytes: Uint8Array) {
  const payload = hs.read(bytes);
  if (ctx.mode === MODE_XX && !answerXx(ctx, hs, payload)) return;
  const { transport, handshakeHash } = hs.split();
  ctx.transport = transport;
  ctx.hs = null;
  ctx.log('info', `handshake done (${ctx.mode === MODE_XX ? 'XX' : 'IK'})`);
  if (ctx.mode === MODE_XX) {
    ctx.code = pairingCode(handshakeHash);
    // The agent waits up to 60 s for the code typed on the phone; its own 4408 ends the wait.
    if (ctx.idleTimer) clearTimeout(ctx.idleTimer);
    ctx.idleTimer = null;
    setState(ctx, 'awaitingApproval');
  }
}

/** Returns false when the agent is not the computer the QR named. */
function answerXx(ctx: ConnCtx, hs: HandshakeState, payload: Uint8Array): boolean {
  const agentKey = hs.remoteStatic()!;
  if (fingerprint(agentKey) !== ctx.pairing!.fingerprint) {
    finish(ctx, 'wrongComputer', 'This is not the right computer');
    return false;
  }
  ctx.pendingAgentKey = toBase64Url(agentKey);
  const info = JSON.parse(dec.decode(payload)) as { agentName?: unknown };
  if (typeof info.agentName === 'string') ctx.agentName = info.agentName;
  const reply = JSON.stringify({ token: ctx.pairing!.token, deviceName: ctx.deviceName });
  sendRaw(ctx, hs.write(enc.encode(reply)));
  return true;
}

function onHello(ctx: ConnCtx, hostName: string) {
  if (ctx.mode === MODE_XX && ctx.pairingKeys && ctx.pairing && ctx.pendingAgentKey) {
    ctx.identity = {
      privateKey: toBase64Url(ctx.pairingKeys.privateKey),
      publicKey: toBase64Url(ctx.pairingKeys.publicKey),
      agentPublicKey: ctx.pendingAgentKey,
      agentFingerprint: ctx.pairing.fingerprint,
      agentName: ctx.agentName ?? hostName,
    };
    ctx.pairing = null;
    ctx.pairingKeys = null;
    void ctx.store.save(ctx.identity);
  }
  ctx.agentName = ctx.agentName ?? hostName;
  ctx.attempt = 0;
  ctx.code = null;
  setState(ctx, 'connected');
  clearTimers(ctx);
  ctx.pingTimer = setInterval(
    () => sendJson(ctx, JSON.stringify({ v: 1, type: 'ping', t: Date.now() })),
    PING_INTERVAL_MS,
  );
  resetIdle(ctx);
}
