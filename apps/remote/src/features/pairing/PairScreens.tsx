import { useEffect, useState } from 'preact/hooks';
import { type Key, t } from '../../lib/i18n/index.ts';
import { type ConnState, TEXT_DECLINED, TEXT_EXPIRED, TEXT_TIMEOUT } from '../../lib/transport/connection.ts';
import * as I from '../../shared/ui/icons.tsx';
import { Frame } from './Frame.tsx';

export { CodeScreen } from './CodeScreen.tsx';
export { KeyboardHold } from './KeyboardHold.tsx';

const SLOW_MS = 3000;

export function ConfirmScreen({ host, onConnect }: { host: string; onConnect: () => void }) {
  return (
    <Frame>
      <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
        <h1>{t('connectTitle')}</h1>
        <p>{t('connectBody')}</p>
      </div>
      <section class="card pc">
        <span class="badge">
          <I.Monitor size={26} />
        </span>
        <span class="lines">
          <span>{t('computer')}</span>
          <span>{t('connectAddress', { host })}</span>
        </span>
      </section>
      <button type="button" class="btn accent wide" onClick={onConnect}>
        {t('connect')}
      </button>
    </Frame>
  );
}

export function DoneScreen({ onOpen }: { onOpen: () => void }) {
  return (
    <Frame center>
      <span class="done-mark">
        <I.Check size={44} />
      </span>
      <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
        <h1 data-testid="status">{t('doneTitle')}</h1>
        <p>{t('doneBody')}</p>
      </div>
      <button type="button" class="btn accent wide" onClick={onOpen}>
        {t('openRemote')}
      </button>
    </Frame>
  );
}

const ERRORS: Record<string, Key> = {
  [TEXT_EXPIRED]: 'errExpired',
  [TEXT_DECLINED]: 'errDeclined',
  [TEXT_TIMEOUT]: 'errTimeout',
};

const STATUS: Record<ConnState, Key> = {
  connecting: 'statusConnecting',
  handshaking: 'statusConnecting',
  awaitingApproval: 'statusConnecting',
  connected: 'doneTitle',
  offline: 'statusReconnecting',
  needsPairing: 'statusNeedsPairing',
  wrongComputer: 'statusWrongComputer',
  rejected: 'statusRejected',
};

export function StatusScreen(props: { state: ConnState; error: string | null; onRetry: () => void }) {
  const { state, error, onRetry } = props;
  const waiting = state === 'connecting' || state === 'offline';
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    setSlow(false);
    if (!waiting) return;
    const timer = setTimeout(() => setSlow(true), SLOW_MS);
    return () => clearTimeout(timer);
  }, [waiting]);
  const errorKey = error ? ERRORS[error] : undefined;
  return (
    <Frame center>
      {waiting || state === 'handshaking' ? <span class="spin" style={{ width: '32px', height: '32px' }} /> : null}
      <h1 data-testid="status">{errorKey ? t(errorKey) : (error ?? t(STATUS[state]))}</h1>
      {waiting && slow && (
        <button type="button" class="btn accent wide" onClick={onRetry}>
          {t('tapToConnect')}
        </button>
      )}
    </Frame>
  );
}
