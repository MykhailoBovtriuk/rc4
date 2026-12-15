import type { ActionName, Os } from '@rc4/proto-ts';
import { useState } from 'preact/hooks';
import type { Key } from '../../lib/i18n/index.ts';
import type { RemoteState } from '../../state.ts';

export type Send = (action: ActionName, args?: object) => void;

export interface Ctx {
  s: RemoteState;
  send: Send;
  can: (action: ActionName) => boolean;
  toast: (key: Key) => void;
}

const TILE_COLORS = ['#5BD08A', '#7FB2FF', '#FFB547', '#FF9B6B', '#A9A2FF', '#FF8F8F', '#FFD66B', '#C9CDD4'];

function colorFor(name: string): string {
  let h = 0;
  for (const ch of name) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
  return TILE_COLORS[h % TILE_COLORS.length]!;
}

export function AppIcon(props: { name: string; iconUrl?: string | null; size?: 24 | 40 | 52 }) {
  const { name, iconUrl, size = 40 } = props;
  const [broken, setBroken] = useState(false);
  const cls = size === 40 ? 'icon' : `icon s${size}`;
  if (iconUrl && !broken) {
    return (
      <span class={cls} aria-hidden="true">
        <img src={iconUrl} alt="" onError={() => setBroken(true)} />
      </span>
    );
  }
  return (
    <span class={cls} aria-hidden="true" style={{ background: colorFor(name) }}>
      {name.slice(0, 1).toUpperCase()}
    </span>
  );
}

export function iconUrlFor(s: RemoteState, appId: string | undefined): string | null {
  return s.apps.find((a) => a.appId === appId)?.iconUrl ?? null;
}

const MAC_KEYS = { undo: '⌘Z', redo: '⇧⌘Z', find: '⌘F', save: '⌘S' };
const PC_KEYS = { undo: 'Ctrl+Z', redo: 'Ctrl+Y', find: 'Ctrl+F', save: 'Ctrl+S' };

export function shortcuts(os: Os | null) {
  return os === 'macos' ? MAC_KEYS : PC_KEYS;
}
