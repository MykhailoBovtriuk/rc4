import { type ConnCtx, clearTimers, finish, setState } from './context.ts';
import { onFrame, startHandshake } from './handshake.ts';
import { CONNECT_TIMEOUT_MS, TEXT_EXPIRED, TEXT_TIMEOUT, type WebSocketLike, backoffDelay } from './types.ts';

function toBytes(data: unknown): Uint8Array | null {
  if (data instanceof ArrayBuffer) return new Uint8Array(data);
  if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  return null;
}

export function open(ctx: ConnCtx) {
  if (ctx.stopped) return;
  if (!ctx.pairing && !ctx.identity) {
    setState(ctx, 'needsPairing');
    return;
  }
  ctx.code = null;
  ctx.error = null;
  ctx.transport = null;
  setState(ctx, 'connecting');
  ctx.log('info', `open ${ctx.url}`);
  const sock = ctx.factory(ctx.url);
  ctx.socket = sock;
  sock.binaryType = 'arraybuffer';
  ctx.openTimer = setTimeout(() => {
    if (sock !== ctx.socket) return;
    ctx.log('warn', `ws did not open in ${CONNECT_TIMEOUT_MS / 1000} s`);
    sock.close(4000, 'open timeout');
    onClose(ctx, 4000);
  }, CONNECT_TIMEOUT_MS);
  wire(ctx, sock);
}

function wire(ctx: ConnCtx, sock: WebSocketLike) {
  sock.onopen = () => {
    if (sock !== ctx.socket) return;
    if (ctx.openTimer) clearTimeout(ctx.openTimer);
    ctx.openTimer = null;
    ctx.log('info', 'ws open');
    startHandshake(ctx);
  };
  sock.onmessage = (ev) => {
    if (sock !== ctx.socket) return;
    const bytes = toBytes(ev.data);
    if (!bytes) {
      sock.close(4400, 'binary frames only');
      return;
    }
    try {
      onFrame(ctx, bytes);
    } catch (e) {
      ctx.log('error', `bad frame: ${e instanceof Error ? e.message : String(e)}`);
      sock.close(4400, 'bad frame');
    }
  };
  sock.onclose = (ev) => {
    if (sock !== ctx.socket) return;
    ctx.log(ev.code === 1000 ? 'info' : 'warn', `ws close code=${ev.code}`);
    onClose(ctx, ev.code);
  };
  sock.onerror = () => {
    if (sock === ctx.socket) ctx.log('error', 'ws error');
  };
}

function onClose(ctx: ConnCtx, closeCode: number) {
  ctx.socket = null;
  ctx.transport = null;
  ctx.hs = null;
  clearTimers(ctx);
  if (ctx.state === 'rejected' || ctx.state === 'wrongComputer') return;
  if (closeCode === 4401) {
    ctx.identity = null;
    void ctx.store.clear();
    finish(ctx, 'needsPairing');
    return;
  }
  if (closeCode === 4403) {
    finish(ctx, 'rejected', TEXT_EXPIRED);
    return;
  }
  if (closeCode === 4408 && ctx.state === 'awaitingApproval') {
    finish(ctx, 'rejected', TEXT_TIMEOUT);
    return;
  }
  setState(ctx, 'offline');
  scheduleRetry(ctx);
}

function scheduleRetry(ctx: ConnCtx) {
  if (ctx.stopped || ctx.retryTimer) return;
  ctx.retryTimer = setTimeout(() => {
    ctx.retryTimer = null;
    ctx.attempt++;
    open(ctx);
  }, backoffDelay(ctx.attempt));
}
