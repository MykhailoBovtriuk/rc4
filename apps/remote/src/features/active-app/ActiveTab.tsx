import type { ActionName } from '@rc4/proto-ts';
import type { FunctionComponent } from 'preact';
import { type Key, t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import * as I from '../../shared/ui/icons.tsx';
import { VolumeRow } from '../../shared/ui/Volume.tsx';
import { Player } from './Player.tsx';
import { Program } from './Program.tsx';
import { Tiles, windowTiles } from './Tiles.tsx';

const TAB_BUTTONS: [ActionName, Key, FunctionComponent<{ size?: number }>][] = [
  ['browser.tabPrev', 'prevTab', I.ChevronLeft],
  ['browser.tabNew', 'newTab', I.Plus],
  ['browser.tabNext', 'nextTab', I.ChevronRight],
];

function Browser({ ctx }: { ctx: Ctx }) {
  const { send, can } = ctx;
  const shown = TAB_BUTTONS.filter(([a]) => can(a));
  return (
    <>
      <VolumeRow ctx={ctx} />
      {shown.length > 0 && (
        <div class="grid3">
          {shown.map(([a, label, Icon]) => (
            <button key={a} type="button" class="btn" aria-label={t(label)} onClick={() => send(a)}>
              <Icon size={24} />
            </button>
          ))}
        </div>
      )}
      {can('browser.tabClose') && (
        <button type="button" class="btn" onClick={() => send('browser.tabClose')}>
          <I.Close size={20} />
          {t('closeTab')}
        </button>
      )}
      <Tiles ctx={ctx} title="window" tiles={windowTiles} />
      <Program ctx={ctx} />
    </>
  );
}

function Generic({ ctx }: { ctx: Ctx }) {
  return (
    <>
      <VolumeRow ctx={ctx} />
      <Tiles ctx={ctx} title="window" tiles={windowTiles} />
      <Program ctx={ctx} edits />
    </>
  );
}

export function ActiveTab({ ctx }: { ctx: Ctx }) {
  const kind = ctx.s.activeApp?.kind ?? 'generic';
  return (
    <div class="main" data-testid={`active-${kind}`}>
      {kind === 'player' ? <Player ctx={ctx} /> : kind === 'browser' ? <Browser ctx={ctx} /> : <Generic ctx={ctx} />}
    </div>
  );
}
