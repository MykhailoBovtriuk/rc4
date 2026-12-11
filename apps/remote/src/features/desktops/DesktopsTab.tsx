import { useRef } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import * as I from '../../shared/ui/icons.tsx';
import { DeskSwitcher } from './DeskSwitcher.tsx';
import { swipeDirection } from './swipe.ts';

function useSwipe({ send, can }: Ctx) {
  const start = useRef<{ x: number; y: number; t: number } | null>(null);
  return {
    onPointerDown: (e: PointerEvent) => {
      start.current = e.isPrimary ? { x: e.clientX, y: e.clientY, t: e.timeStamp } : null;
    },
    onPointerUp: (e: PointerEvent) => {
      const from = start.current;
      start.current = null;
      if (!from) return;
      const dir = swipeDirection(e.clientX - from.x, e.clientY - from.y, e.timeStamp - from.t);
      if (dir === 'left' && can('desktop.next')) send('desktop.next');
      if (dir === 'right' && can('desktop.prev')) send('desktop.prev');
    },
    onPointerCancel: () => {
      start.current = null;
    },
  };
}

export function DesktopsTab({ ctx }: { ctx: Ctx }) {
  const { send, can } = ctx;
  const swipe = useSwipe(ctx);
  return (
    <div class="main swipe-zone" data-testid="desktops" {...swipe}>
      {(can('desktop.next') || can('desktop.prev')) && <DeskSwitcher ctx={ctx} />}
      <div class="grid2">
        {can('desktop.overview') && (
          <button type="button" class="tile" onClick={() => send('desktop.overview')}>
            <I.Overview size={22} />
            <span>{t('overview')}</span>
          </button>
        )}
        {can('desktop.showDesktop') && (
          <button type="button" class="tile" onClick={() => send('desktop.showDesktop')}>
            <I.ShowDesktop size={22} />
            <span>{t('showDesktop')}</span>
          </button>
        )}
      </div>
    </div>
  );
}
