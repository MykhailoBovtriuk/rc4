import { encodeCmd } from '@rc4/proto-ts';
import { type ConnCtx, clearRetry, clearTimers, createCtx, finish, sendJson } from './context.ts';
import { open } from './socket.ts';
import type { Connection, ConnectionOptions } from './types.ts';

export * from './types.ts';

const isPointer = (a: string) => a.startsWith('pointer.');

function reconnect(ctx: ConnCtx) {
  if (ctx.state !== 'connecting' && ctx.state !== 'offline') return;
  clearRetry(ctx);
  const stale = ctx.socket;
  ctx.socket = null;
  clearTimers(ctx);
  stale?.close(4000, 'reconnect');
  ctx.log('info', 'reconnect now');
  open(ctx);
}

function forget(ctx: ConnCtx) {
  if (ctx.state === 'connected') sendJson(ctx, encodeCmd(ctx.nextId++, 'session.forget'));
  ctx.identity = null;
  ctx.pairing = null;
  ctx.agentName = null;
  clearRetry(ctx);
  void ctx.store.clear();
  finish(ctx, 'needsPairing');
}

function confirmCode(ctx: ConnCtx, typed: string): boolean {
  const digits = typed.replace(/\s/g, '');
  if (ctx.state !== 'awaitingApproval' || digits !== ctx.code) return false;
  return sendJson(ctx, JSON.stringify({ code: digits }));
}

export function createConnection(opts: ConnectionOptions): Connection {
  const ctx = createCtx(opts);
  open(ctx);
  return {
    get state() {
      return ctx.state;
    },
    get code() {
      return ctx.code;
    },
    get error() {
      return ctx.error;
    },
    get agentName() {
      return ctx.agentName;
    },
    onState(cb) {
      ctx.stateListeners.add(cb);
      return () => ctx.stateListeners.delete(cb);
    },
    onMessage(cb) {
      ctx.messageListeners.add(cb);
      return () => ctx.messageListeners.delete(cb);
    },
    send(action, args) {
      if (ctx.state !== 'connected') return false;
      return sendJson(ctx, encodeCmd(isPointer(action) ? null : ctx.nextId++, action, args));
    },
    wake() {
      if (ctx.state !== 'offline') return;
      clearRetry(ctx);
      open(ctx);
    },
    reconnect: () => reconnect(ctx),
    confirmCode: (typed) => confirmCode(ctx, typed),
    forget: () => forget(ctx),
    close() {
      ctx.stopped = true;
      clearRetry(ctx);
      finish(ctx, 'offline');
    },
  };
}
