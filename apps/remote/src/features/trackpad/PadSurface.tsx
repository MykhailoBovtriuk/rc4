import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import { Pointer } from '../../shared/ui/icons.tsx';
import { TrackpadGesture } from './trackpad.ts';

export function PadSurface({ ctx }: { ctx: Ctx }) {
  const { send, can } = ctx;
  const gesture = useMemo(() => new TrackpadGesture((action, args) => can(action) && send(action, args)), [send]);
  const [touching, setTouching] = useState(false);
  const [used, setUsed] = useState(false);
  const active = useRef(new Set<number>());

  useEffect(() => () => gesture.cancel(), [gesture]);

  const end = (e: PointerEvent) => {
    if (!active.current.delete(e.pointerId)) return;
    gesture.up(e.pointerId, e.clientX, e.clientY);
    setTouching(active.current.size > 0);
  };

  return (
    <div
      class={touching ? 'pad-surface touching' : 'pad-surface'}
      role="application"
      aria-label={t('trackpadSurface')}
      data-testid="trackpad"
      onPointerDown={(e) => {
        (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
        active.current.add(e.pointerId);
        gesture.down(e.pointerId, e.clientX, e.clientY);
        setTouching(true);
        setUsed(true);
      }}
      onPointerMove={(e) => active.current.has(e.pointerId) && gesture.move(e.pointerId, e.clientX, e.clientY)}
      onPointerUp={end}
      onPointerCancel={end}
      onContextMenu={(e) => e.preventDefault()}
    >
      {!used && (
        <div class="pad-idle">
          <Pointer size={32} />
          <span>{t('trackpadHint')}</span>
          <span>{t('trackpadHint2')}</span>
        </div>
      )}
    </div>
  );
}
