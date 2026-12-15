import type { AppInfo } from '@rc4/proto-ts';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { Ctx } from '../../shared/ui/common.tsx';

const HOLD_MS = 550;

/** Holding an app tile asks to quit it; the click that ends the hold must not also open it. */
export function useHoldToQuit(can: Ctx['can']) {
  const [quitting, setQuitting] = useState<AppInfo | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const held = useRef(false);

  useEffect(
    () => () => {
      if (timer.current) clearTimeout(timer.current);
    },
    [],
  );

  const press = (app: AppInfo) => {
    held.current = false;
    if (!can('app.quit')) return;
    timer.current = setTimeout(() => {
      held.current = true;
      timer.current = null;
      setQuitting(app);
    }, HOLD_MS);
  };
  const release = () => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
  };
  return { quitting, setQuitting, press, release, wasHeld: () => held.current };
}
