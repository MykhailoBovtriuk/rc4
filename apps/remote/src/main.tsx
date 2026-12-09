import { render } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { defaultDeviceName } from './deviceName.ts';
import { parseHash } from './pairing/parseHash.ts';
import { ConnectedScreen } from './screens/ConnectedScreen.tsx';
import { PairScreen } from './screens/PairScreen.tsx';
import { eventLog } from './log.ts';
import { LogPanel } from './screens/LogPanel.tsx';
import { loadIdentity } from './storage/identity.ts';
import { type Connection, createConnection } from './transport/connection.ts';

function App({ conn }: { conn: Connection }) {
  const [state, setState] = useState(conn.state);
  useEffect(() => {
    // The socket may have moved on before this effect subscribed.
    setState(conn.state);
    return conn.onState(setState);
  }, [conn]);
  const [showLogs, setShowLogs] = useState(false);
  const screen =
    state === 'connected' ? (
      <ConnectedScreen agentName={conn.agentName} onLouder={() => conn.send('volume.step', { delta: 0.05 })} />
    ) : (
      <PairScreen state={state} code={conn.code} error={conn.error} onRetry={() => conn.reconnect()} />
    );
  return (
    <div class="shell">
      <div class="content">{screen}</div>
      {showLogs && <LogPanel log={eventLog} />}
      <footer>
        <button type="button" class="small" onClick={() => setShowLogs(!showLogs)}>
          {showLogs ? 'Hide logs' : 'Show logs'}
        </button>
      </footer>
    </div>
  );
}

eventLog.add('info', `browser ${navigator.userAgent}`);
eventLog.add('info', `secure context ${String(window.isSecureContext)}`);
window.addEventListener('error', (e) => eventLog.add('error', `${e.message} @ ${e.filename}:${e.lineno}`));
window.addEventListener('unhandledrejection', (e) => eventLog.add('error', `unhandled: ${String(e.reason)}`));

// iOS opens a scanned URL that differs only in the hash inside the existing tab, without reloading.
window.addEventListener('hashchange', () => {
  if (parseHash(location.hash)) location.reload();
});

async function boot() {
  const pairing = parseHash(location.hash);
  if (location.hash) history.replaceState(null, '', location.pathname);
  const identity = await loadIdentity().catch(() => null);
  const conn = createConnection({
    url: `ws://${location.host}/ws`,
    identity,
    pairing,
    deviceName: defaultDeviceName(navigator.userAgent),
    log: (level, message) => eventLog.add(level, message),
  });
  document.addEventListener('visibilitychange', () => {
    eventLog.add('info', `page ${document.visibilityState}`);
    if (document.visibilityState === 'visible') conn.reconnect();
  });
  render(<App conn={conn} />, document.getElementById('app')!);
}

void boot();
