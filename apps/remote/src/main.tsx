import { render } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { defaultDeviceName } from './deviceName.ts';
import { parseHash } from './pairing/parseHash.ts';
import { ConnectedScreen } from './screens/ConnectedScreen.tsx';
import { PairScreen } from './screens/PairScreen.tsx';
import { loadIdentity } from './storage/identity.ts';
import { type Connection, createConnection } from './transport/connection.ts';

function App({ conn }: { conn: Connection }) {
  const [state, setState] = useState(conn.state);
  useEffect(() => {
    // The socket may have moved on before this effect subscribed.
    setState(conn.state);
    return conn.onState(setState);
  }, [conn]);
  if (state === 'connected') {
    return <ConnectedScreen agentName={conn.agentName} onLouder={() => conn.send('volume.step', { delta: 0.05 })} />;
  }
  return <PairScreen state={state} code={conn.code} error={conn.error} />;
}

async function boot() {
  const pairing = parseHash(location.hash);
  if (location.hash) history.replaceState(null, '', location.pathname);
  const identity = await loadIdentity().catch(() => null);
  const conn = createConnection({
    url: `ws://${location.host}/ws`,
    identity,
    pairing,
    deviceName: defaultDeviceName(navigator.userAgent),
  });
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') conn.wake();
  });
  render(<App conn={conn} />, document.getElementById('app')!);
}

void boot();
