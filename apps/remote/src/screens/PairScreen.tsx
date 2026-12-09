import { useEffect, useState } from 'preact/hooks';
import type { ConnState } from '../transport/connection.ts';

const SLOW_MS = 3000;

export function PairScreen(props: {
  state: ConnState;
  code: string | null;
  error: string | null;
  onRetry: () => void;
}) {
  const { state, code, error, onRetry } = props;
  const waiting = state === 'connecting' || state === 'offline';
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    setSlow(false);
    if (!waiting) return;
    const t = setTimeout(() => setSlow(true), SLOW_MS);
    return () => clearTimeout(t);
  }, [waiting]);
  if (state === 'awaitingApproval' && code) {
    return (
      <main>
        <h1>Confirm on the computer</h1>
        <p>Code:</p>
        <div class="code" data-testid="pairing-code">
          {code}
        </div>
        <p>Check that the computer shows the same code.</p>
      </main>
    );
  }
  const text: Record<ConnState, string> = {
    connecting: 'Connecting…',
    handshaking: 'Connecting…',
    awaitingApproval: 'Connecting…',
    connected: 'Connected',
    offline: 'Reconnecting…',
    needsPairing: 'Scan the QR code on the computer',
    wrongComputer: 'This is not the right computer',
    rejected: 'The connection was refused',
  };
  return (
    <main>
      <h1 data-testid="status">{error ?? text[state]}</h1>
      {waiting && slow && (
        <button type="button" onClick={onRetry}>
          Tap to connect
        </button>
      )}
    </main>
  );
}
