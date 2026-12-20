import { render } from 'preact';
import '@fontsource-variable/inter/wght.css';
import './shared/ui/styles.css';
import { App, type Session } from './app.tsx';
import { defaultDeviceName } from './lib/deviceName.ts';
import { setLocale } from './lib/i18n/index.ts';
import { eventLog } from './lib/log.ts';
import { parseHash } from './lib/pairing/parseHash.ts';
import { remoteStore } from './state.ts';
import { lockPageScroll } from './lib/scrollLock.ts';
import { measureLayout } from './lib/layoutProbe.ts';
import { loadIdentity } from './lib/storage/identity.ts';
import { applyTheme } from './lib/theme.ts';
import { createConnection } from './lib/transport/connection.ts';

// The computer puts its theme into the page, so even the first screen is right.
applyTheme(document.documentElement.dataset.theme === 'light' ? 'light' : 'dark');

eventLog.add('info', `browser ${navigator.userAgent}`);
eventLog.add('info', `secure context ${String(window.isSecureContext)}`);
window.addEventListener('error', (e) => eventLog.add('error', `${e.message} @ ${e.filename}:${e.lineno}`));
window.addEventListener('unhandledrejection', (e) => eventLog.add('error', `unhandled: ${String(e.reason)}`));

// The remote never scrolls or zooms, also in Safari, which pans pages despite overflow: hidden.
lockPageScroll(document);
let lastProbe = 0;
const probeLayout = () => {
  if (Date.now() - lastProbe < 1000) return;
  lastProbe = Date.now();
  eventLog.add('info', measureLayout());
};
window.addEventListener('scroll', () => {
  if (!window.scrollX && !window.scrollY) return;
  probeLayout();
  window.scrollTo(0, 0);
});
window.visualViewport?.addEventListener('resize', () => setTimeout(probeLayout, 300));
setTimeout(probeLayout, 2000);

// iOS opens a scanned URL that differs only in the hash inside the existing tab, without reloading.
window.addEventListener('hashchange', () => {
  if (parseHash(location.hash)) location.reload();
});

async function boot() {
  const pairing = parseHash(location.hash);
  if (location.hash) history.replaceState(null, '', location.pathname);
  const identity = await loadIdentity().catch(() => null);
  let session: Session | null = null;
  // The socket opens only on the user's tap: one opened right after a Camera scan stalls about 30 s on iOS.
  const start = (): Session => {
    const conn = createConnection({
      url: `ws://${location.host}/ws`,
      identity: pairing ? null : identity,
      pairing,
      deviceName: defaultDeviceName(navigator.userAgent),
      log: (level, message) => eventLog.add(level, message),
    });
    conn.onMessage((m) => {
      if (m.type === 'state' && m.key === 'language') setLocale(m.value);
      if (m.type === 'state' && m.key === 'theme') applyTheme(m.value);
    });
    session = { conn, remote: remoteStore((cb) => conn.onMessage(cb)) };
    return session;
  };
  document.addEventListener('visibilitychange', () => {
    eventLog.add('info', `page ${document.visibilityState}`);
    if (document.visibilityState === 'visible') session?.conn.reconnect();
  });
  render(<App start={start} pairing={pairing !== null} host={location.hostname} />, document.getElementById('app')!);
}

void boot();
