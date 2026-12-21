import { useEffect } from 'preact/hooks';
import type { Api } from '../api.ts';
import { format, tableFor } from '../i18n.ts';
import { useStatus } from '../useStatus.ts';

const CLOSE_AFTER_MS = 1500;

/** Shown only while macOS withholds Accessibility; closes itself once it is granted. */
export function Access({ api }: { api: Api }) {
  const [s, refresh] = useStatus(api, false);
  const granted = s?.perms.accessibility ?? false;
  useEffect(() => {
    if (!granted) return;
    const timer = setTimeout(() => void api.closeWindow(), CLOSE_AFTER_MS);
    return () => clearTimeout(timer);
  }, [granted]);
  if (!s) return null;
  const t = tableFor(s.lang, s.os);
  document.documentElement.lang = s.lang;
  return (
    <main class="main solo">
      {s.updatedTo && <span class="ok">✓ {format(t, 'updatedTitle', { version: s.updatedTo })}</span>}
      <div class="head">
        <h1>{t.needAccessTitle}</h1>
        <p class="body">{t.needAccessBody}</p>
      </div>
      <div class="row">
        <span class="text">
          <span class="name">
            {t.permAccessibility} <span class="tag req">· {t.required}</span>
          </span>
          <span class="why">{t.permAccessibilityWhy}</span>
        </span>
        {granted ? (
          <span class="ok">{t.granted}</span>
        ) : (
          <button class="btn primary" onClick={() => void api.openPermission('accessibility').then(refresh)}>
            {t.needAccessButton}
          </button>
        )}
      </div>
      <span class={granted ? 'ok' : 'wait'} role="status">
        {granted ? t.needAccessGranted : t.needAccessWaiting}
      </span>
      <p class="hint-box">{t.accessStuck}</p>
      <div class="foot">
        <button class="btn" onClick={() => void api.closeWindow()}>
          {t.later}
        </button>
      </div>
    </main>
  );
}
