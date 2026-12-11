import { useEffect, useRef, useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';

const HOLD_MS = 250;

/** A short tap clicks; holding past HOLD_MS presses the button down for dragging. */
function useLeftButton(send: Ctx['send']) {
  const [leftDown, setLeftDown] = useState(false);
  const holdTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const held = useRef(false);

  useEffect(
    () => () => {
      if (holdTimer.current) clearTimeout(holdTimer.current);
      if (held.current) send('pointer.up', { button: 'left' });
    },
    [send],
  );

  const press = () => {
    setLeftDown(true);
    held.current = false;
    holdTimer.current = setTimeout(() => {
      held.current = true;
      send('pointer.down', { button: 'left' });
    }, HOLD_MS);
  };
  const release = () => {
    if (!holdTimer.current && !held.current) return;
    if (holdTimer.current) clearTimeout(holdTimer.current);
    holdTimer.current = null;
    setLeftDown(false);
    if (held.current) send('pointer.up', { button: 'left' });
    else send('pointer.click', { button: 'left', count: 1 });
    held.current = false;
  };
  return { leftDown, press, release };
}

export function PadButtons({ send }: { send: Ctx['send'] }) {
  const { leftDown, press, release } = useLeftButton(send);
  return (
    <div class="pad-buttons">
      <button
        type="button"
        class={leftDown ? 'down' : ''}
        onPointerDown={press}
        onPointerUp={release}
        onPointerCancel={release}
        onContextMenu={(e) => e.preventDefault()}
      >
        <span>{t('leftClick')}</span>
        <span>{t('click')}</span>
      </button>
      <button type="button" onClick={() => send('pointer.click', { button: 'left', count: 2 })}>
        <span>{t('doubleClick')}</span>
        <span>{t('click')}</span>
      </button>
      <button type="button" onClick={() => send('pointer.click', { button: 'right', count: 1 })}>
        <span>{t('rightClick')}</span>
        <span>{t('click')}</span>
      </button>
    </div>
  );
}
