import type { AppInfo } from '@rc4/proto-ts';
import { useEffect } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import { AppIcon, type Ctx } from '../../shared/ui/common.tsx';
import { Dialog } from '../../shared/ui/Dialog.tsx';
import { useHoldToQuit } from './useHoldToQuit.ts';

type Hold = ReturnType<typeof useHoldToQuit>;

function AppTile({ ctx, app, hold, onOpened }: { ctx: Ctx; app: AppInfo; hold: Hold; onOpened: () => void }) {
  const activeId = ctx.s.activeApp?.appId;
  const active = app.appId === activeId || (!activeId && app.active);
  return (
    <button
      type="button"
      class={active ? 'app-tile active' : 'app-tile'}
      aria-current={active ? 'true' : undefined}
      disabled={!ctx.can('app.activate')}
      onPointerDown={() => hold.press(app)}
      onPointerUp={hold.release}
      onPointerLeave={hold.release}
      onPointerCancel={hold.release}
      onContextMenu={(e) => e.preventDefault()}
      onClick={() => {
        if (hold.wasHeld()) return;
        ctx.send('app.activate', { appId: app.appId });
        onOpened();
      }}
    >
      <AppIcon name={app.name} iconUrl={app.iconUrl} size={52} />
      <span>{app.name}</span>
    </button>
  );
}

export function AppsTab({ ctx, onOpened }: { ctx: Ctx; onOpened: () => void }) {
  const { s, send, can } = ctx;
  const hold = useHoldToQuit(can);
  const { quitting, setQuitting } = hold;
  useEffect(() => {
    if (can('app.list')) send('app.list');
  }, []);

  return (
    <div class="main">
      <div class="row-between">
        <h2 style={{ fontSize: '15px', fontWeight: 600 }}>{t('running', { count: s.apps.length })}</h2>
      </div>
      {s.apps.length === 0 ? (
        <p class="hint">{t('noApps')}</p>
      ) : (
        <div class="grid3">
          {s.apps.map((app) => (
            <AppTile key={app.appId} ctx={ctx} app={app} hold={hold} onOpened={onOpened} />
          ))}
        </div>
      )}
      <p class="hint">{t('appsHint')}</p>
      {quitting && (
        <Dialog
          title={t('quitTitle', { name: quitting.name })}
          body={t('quitBody')}
          confirm={t('quitApp')}
          onConfirm={() => {
            send('app.quit', { appId: quitting.appId });
            setQuitting(null);
          }}
          onCancel={() => setQuitting(null)}
        />
      )}
    </div>
  );
}
