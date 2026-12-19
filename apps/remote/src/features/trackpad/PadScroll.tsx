import { useEffect, useMemo, useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import { ScrollStrip } from './scrollStrip.ts';

/** The narrow scrollbar-like strip on the right edge of the trackpad. */
export function PadScroll({ ctx }: { ctx: Ctx }) {
  const { send, can } = ctx;
  const strip = useMemo(() => new ScrollStrip((action, args) => can(action) && send(action, args)), [send]);
  const [touching, setTouching] = useState(false);

  useEffect(() => () => strip.cancel(), [strip]);

  const end = (e: PointerEvent) => {
    strip.up(e.pointerId, e.clientY);
    setTouching(false);
  };

  return (
    <div
      class={touching ? 'pad-scroll touching' : 'pad-scroll'}
      role="application"
      aria-label={t('trackpadScroll')}
      data-testid="trackpad-scroll"
      onPointerDown={(e) => {
        (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
        strip.down(e.pointerId, e.clientY);
        setTouching(true);
      }}
      onPointerMove={(e) => strip.move(e.pointerId, e.clientY)}
      onPointerUp={end}
      onPointerCancel={end}
      onContextMenu={(e) => e.preventDefault()}
    >
      <span class="pad-scroll-grip" />
    </div>
  );
}
