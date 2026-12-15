import type { ActionName } from '@rc4/proto-ts';
import type { ComponentChildren } from 'preact';
import { type Key, t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import * as I from '../../shared/ui/icons.tsx';

export interface TileDef {
  action: ActionName;
  label: Key;
  icon: ComponentChildren;
  keys?: string;
}

export function Tiles({ ctx, title, tiles }: { ctx: Ctx; title: Key; tiles: TileDef[] }) {
  const shown = tiles.filter((x) => ctx.can(x.action));
  if (shown.length === 0) return null;
  return (
    <section class="section" aria-label={t(title)}>
      <h2>{t(title)}</h2>
      <div class="grid2">
        {shown.map((x) => (
          <button key={x.action} type="button" class="tile" onClick={() => ctx.send(x.action)}>
            {x.icon}
            <span>{t(x.label)}</span>
            {x.keys && <span class="keys">{x.keys}</span>}
          </button>
        ))}
      </div>
    </section>
  );
}

export const windowTiles: TileDef[] = [
  { action: 'window.fullscreen', label: 'fullscreen', icon: <I.Fullscreen size={22} /> },
  { action: 'window.minimize', label: 'minimize', icon: <I.Minimize size={22} /> },
  { action: 'window.new', label: 'newWindow', icon: <I.NewWindow size={22} /> },
  { action: 'window.close', label: 'closeWindow', icon: <I.Close size={22} /> },
];

