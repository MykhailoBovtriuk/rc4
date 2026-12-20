import type { Outgoing } from '@rc4/proto-ts';
import { describe, expect, it } from 'vitest';
import { initialState, reduce, remoteStore } from '../src/state.ts';

const hello: Outgoing = {
  v: 1,
  type: 'hello',
  agentVersion: '0.0.1',
  os: 'macos',
  hostName: 'desk',
  capabilities: ['volume.set', 'media.playPause'],
};

describe('reduce', () => {
  it('takes capabilities, os and host from hello', () => {
    const s = reduce(initialState, hello);
    expect(s.caps.has('media.playPause')).toBe(true);
    expect(s.caps.has('power.lock')).toBe(false);
    expect(s.os).toBe('macos');
    expect(s.hostName).toBe('desk');
  });

  it('hello drops state from an earlier session', () => {
    let s = reduce(initialState, { v: 1, type: 'state', key: 'volume', value: { level: 0.5, muted: false } });
    s = reduce(s, hello);
    expect(s.volume).toBeNull();
  });

  it('stores each state push under its key', () => {
    let s = reduce(initialState, { v: 1, type: 'state', key: 'volume', value: { level: 0.4, muted: true } });
    s = reduce(s, { v: 1, type: 'state', key: 'activeApp', value: { appId: 'a', name: 'A', kind: 'player' } });
    s = reduce(s, { v: 1, type: 'state', key: 'apps', value: [{ appId: 'a', name: 'A', kind: 'player', active: true }] });
    s = reduce(s, { v: 1, type: 'state', key: 'desktop', value: { current: 1, total: 3 } });
    expect(s.volume).toEqual({ level: 0.4, muted: true });
    expect(s.activeApp?.kind).toBe('player');
    expect(s.apps).toHaveLength(1);
    expect(s.desktop).toEqual({ current: 1, total: 3 });
  });

  it('keeps brightness, and null when the screen cannot be dimmed', () => {
    expect(initialState.brightness).toBeNull();
    let s = reduce(initialState, { v: 1, type: 'state', key: 'brightness', value: { level: 0.7 } });
    expect(s.brightness).toEqual({ level: 0.7 });
    s = reduce(s, { v: 1, type: 'state', key: 'brightness', value: null });
    expect(s.brightness).toBeNull();
  });

  it('counts errors so the same error twice shows twice', () => {
    const err: Outgoing = { v: 1, type: 'err', code: 'PERMISSION', id: 3, message: 'x', permission: 'accessibility' };
    const a = reduce(initialState, err);
    const b = reduce(a, err);
    expect(a.error).toEqual({ code: 'PERMISSION', permission: 'accessibility', seq: 1 });
    expect(b.error?.seq).toBe(2);
  });

  it('keeps rate-limit errors silent', () => {
    const s = reduce(initialState, { v: 1, type: 'err', code: 'RATE_LIMIT', id: 1, message: 'x' });
    expect(s).toBe(initialState);
  });

  it('ignores ack and pong', () => {
    expect(reduce(initialState, { v: 1, type: 'ack', id: 1 })).toBe(initialState);
    expect(reduce(initialState, { v: 1, type: 'pong', t: 1 })).toBe(initialState);
  });
});

describe('remoteStore', () => {
  it('keeps messages that arrive before anyone subscribes', () => {
    let deliver: (m: Outgoing) => void = () => {};
    const store = remoteStore((cb) => {
      deliver = cb;
      return () => {};
    });
    deliver(hello);
    let calls = 0;
    store.subscribe(() => calls++);
    deliver({ v: 1, type: 'state', key: 'power', value: { locked: false, screenOn: true } });
    expect(store.get().hostName).toBe('desk');
    expect(store.get().power?.screenOn).toBe(true);
    expect(calls).toBe(1);
  });
});
