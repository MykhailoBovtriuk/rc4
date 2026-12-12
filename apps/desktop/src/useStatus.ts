import { useEffect, useState } from 'preact/hooks';
import type { Api, Status } from './api.ts';

const POLL_MS = 1000;

/** Polls while visible: Accessibility granted in System Settings has no event to listen to. */
export function useStatus(api: Api, withPair: boolean): [Status | null, () => void] {
  const [status, setStatus] = useState<Status | null>(null);
  const refresh = () => void api.status(withPair).then(setStatus, () => {});
  useEffect(() => {
    refresh();
    api.onChanged(refresh);
    const timer = setInterval(() => {
      if (document.visibilityState === 'visible') refresh();
    }, POLL_MS);
    return () => clearInterval(timer);
  }, []);
  return [status, refresh];
}
