import type {
  ActionName,
  ActiveApp,
  AppInfo,
  BrightnessState,
  DesktopState,
  ErrorCode,
  NowPlaying,
  Os,
  Outgoing,
  PowerState,
  VolumeState,
} from '@rc4/proto-ts';

export interface RemoteState {
  caps: ReadonlySet<string>;
  os: Os | null;
  hostName: string | null;
  volume: VolumeState | null;
  /** Built-in screen; null where it cannot be dimmed from here. */
  brightness: BrightnessState | null;
  nowPlaying: NowPlaying | null;
  apps: AppInfo[];
  activeApp: ActiveApp | null;
  desktop: DesktopState | null;
  power: PowerState | null;
  error: { code: ErrorCode; permission: string | null; seq: number } | null;
}

export const initialState: RemoteState = {
  caps: new Set(),
  os: null,
  hostName: null,
  volume: null,
  brightness: null,
  nowPlaying: null,
  apps: [],
  activeApp: null,
  desktop: null,
  power: null,
  error: null,
};

export function reduce(s: RemoteState, m: Outgoing): RemoteState {
  switch (m.type) {
    case 'hello':
      return { ...initialState, caps: new Set(m.capabilities), os: m.os, hostName: m.hostName };
    case 'state':
      return { ...s, [m.key]: m.value };
    case 'err':
      if (m.code === 'RATE_LIMIT') return s;
      return { ...s, error: { code: m.code, permission: m.permission ?? null, seq: (s.error?.seq ?? 0) + 1 } };
    default:
      return s;
  }
}

export interface RemoteStore {
  get(): RemoteState;
  subscribe(cb: () => void): () => void;
}

/** Subscribes at once, so a `hello` that lands before the UI mounts is not lost. */
export function remoteStore(onMessage: (cb: (m: Outgoing) => void) => () => void): RemoteStore {
  let state = initialState;
  const listeners = new Set<() => void>();
  onMessage((m) => {
    const next = reduce(state, m);
    if (next === state) return;
    state = next;
    for (const cb of listeners) cb();
  });
  return {
    get: () => state,
    subscribe(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
  };
}

/** The phone cannot see the screen then, so it should not steer what it cannot see. */
export function screenOff(s: RemoteState): boolean {
  return !!s.power && (!s.power.screenOn || s.power.locked);
}

const WHILE_OFF: ReadonlySet<ActionName> = new Set(['power.wake', 'power.screenOff', 'session.forget']);

export function allowedWhileOff(action: ActionName): boolean {
  return WHILE_OFF.has(action);
}
