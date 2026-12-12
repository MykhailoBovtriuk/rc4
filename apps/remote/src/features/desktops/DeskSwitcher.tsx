import { t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import * as I from '../../shared/ui/icons.tsx';

function DeskNumbers({ ctx, current, total }: { ctx: Ctx; current: number | null; total: number }) {
  return (
    <div class="desk-nums">
      {Array.from({ length: Math.min(total, 16) }, (_, i) => i + 1).map((n) => (
        <button
          key={n}
          type="button"
          class={n === current ? 'on' : ''}
          aria-pressed={n === current}
          aria-label={t('desktopN', { n })}
          onClick={() => ctx.send('desktop.goto', { index: n })}
        >
          {n}
        </button>
      ))}
    </div>
  );
}

export function DeskSwitcher({ ctx }: { ctx: Ctx }) {
  const { s, send, can } = ctx;
  const current = s.desktop?.current ?? null;
  const total = s.desktop?.total ?? null;
  return (
    <section class="card desk-card" aria-label={t('tabDesktops')}>
      <div class="desk-row">
        <button
          type="button"
          class="round"
          aria-label={t('prevDesktop')}
          disabled={!can('desktop.prev')}
          onClick={() => send('desktop.prev')}
        >
          <I.ChevronLeft size={28} />
        </button>
        <div class="desk-now">
          {current !== null && total !== null ? (
            <span data-testid="desktop-of">{t('desktopOf', { current, total })}</span>
          ) : (
            <span>{t('tabDesktops')}</span>
          )}
        </div>
        <button
          type="button"
          class="round"
          aria-label={t('nextDesktop')}
          disabled={!can('desktop.next')}
          onClick={() => send('desktop.next')}
        >
          <I.ChevronRight size={28} />
        </button>
      </div>
      {can('desktop.goto') && total !== null && total > 1 && <DeskNumbers ctx={ctx} current={current} total={total} />}
      <p class="hint">{t('swipeHint')}</p>
    </section>
  );
}
