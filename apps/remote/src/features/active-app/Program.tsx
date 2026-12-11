import { useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import { type Ctx, shortcuts } from '../../shared/ui/common.tsx';
import { Dialog } from '../../shared/ui/Dialog.tsx';
import * as I from '../../shared/ui/icons.tsx';
import type { TileDef } from './Tiles.tsx';

const editTiles = (keys: ReturnType<typeof shortcuts>): TileDef[] => [
  { action: 'edit.undo', label: 'undo', icon: <I.Undo size={22} />, keys: keys.undo },
  { action: 'edit.redo', label: 'redo', icon: <I.Redo size={22} />, keys: keys.redo },
  { action: 'edit.find', label: 'find', icon: <I.Search size={22} />, keys: keys.find },
  { action: 'edit.save', label: 'save', icon: <I.Save size={22} />, keys: keys.save },
];

/** Edit actions the app's menu has (all of them where the computer cannot tell), and Quit. */
export function Program({ ctx, edits = false }: { ctx: Ctx; edits?: boolean }) {
  const app = ctx.s.activeApp;
  const [asking, setAsking] = useState(false);
  const listed = app?.actions;
  const tiles = edits ? editTiles(shortcuts(ctx.s.os)).filter((x) => !listed || listed.includes(x.action)) : [];
  const canQuit = !!app && ctx.can('app.quit');
  const shown = tiles.filter((x) => ctx.can(x.action));
  if (shown.length === 0 && !canQuit) return null;
  return (
    <section class="section" aria-label={t('program')}>
      <h2>{t('program')}</h2>
      <div class="grid2">
        {shown.map((x) => (
          <button key={x.action} type="button" class="tile" onClick={() => ctx.send(x.action)}>
            {x.icon}
            <span>{t(x.label)}</span>
            {x.keys && <span class="keys">{x.keys}</span>}
          </button>
        ))}
        {canQuit && (
          <button type="button" class="tile danger" onClick={() => setAsking(true)}>
            <I.Close size={22} />
            <span>{t('quitApp')}</span>
          </button>
        )}
      </div>
      {asking && app && (
        <Dialog
          title={t('quitTitle', { name: app.name })}
          body={t('quitBody')}
          confirm={t('quitApp')}
          onConfirm={() => {
            ctx.send('app.quit', { appId: app.appId });
            setAsking(false);
          }}
          onCancel={() => setAsking(false)}
        />
      )}
    </section>
  );
}

