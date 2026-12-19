import type { ActionName } from '@rc4/proto-ts';
import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import { locale, onLocale, t } from './lib/i18n/index.ts';
import { eventLog } from './lib/log.ts';
import { LogPanel } from './features/log/LogPanel.tsx';
import { allowedWhileOff, type RemoteStore, screenOff } from './state.ts';
import type { Connection } from './lib/transport/connection.ts';
import type { Ctx } from './shared/ui/common.tsx';
import { CodeScreen, ConfirmScreen, DoneScreen, KeyboardHold, StatusScreen } from './features/pairing/PairScreens.tsx';
import { Shell, type Tab, errorKey, useToast } from './shared/ui/Shell.tsx';
import { ActiveTab } from './features/active-app/ActiveTab.tsx';
import { AppsTab } from './features/apps/AppsTab.tsx';
import { ControlTab } from './features/control/ControlTab.tsx';
import { DesktopsTab } from './features/desktops/DesktopsTab.tsx';
import { TrackpadTab } from './features/trackpad/TrackpadTab.tsx';

export interface Session {
  conn: Connection;
  remote: RemoteStore;
}

function useSubscribe<T>(get: () => T, subscribe: (cb: () => void) => () => void, deps: unknown[]): T {
  const [value, setValue] = useState(get);
  useEffect(() => {
    setValue(get);
    return subscribe(() => setValue(get));
  }, deps);
  return value;
}

/** A sleeping Mac drops the link; a phone coming back from the background reconnects sooner. */
const LOST_MS = 3000;

function useLost(online: boolean): boolean {
  const [lost, setLost] = useState(false);
  useEffect(() => {
    if (online) {
      setLost(false);
      return;
    }
    const timer = setTimeout(() => setLost(true), LOST_MS);
    return () => clearTimeout(timer);
  }, [online]);
  return lost;
}

function Remote({ session, logs, setLogs }: { session: Session; logs: boolean; setLogs: (v: boolean) => void }) {
  const { conn, remote } = session;
  const s = useSubscribe(remote.get, remote.subscribe, [remote]);
  const connState = useSubscribe(() => conn.state, (cb) => conn.onState(cb), [conn]);
  const [tab, setTab] = useState<Tab>('active');
  const [toast, showToast] = useToast();
  useEffect(() => {
    if (s.error) showToast(t(errorKey(s.error)));
  }, [s.error?.seq]);
  const off = screenOff(s);
  const online = connState === 'connected';
  const lost = useLost(online);
  useEffect(() => {
    if (off || lost) setTab('control');
  }, [off, lost]);
  const send = useCallback(
    (action: ActionName, args?: object) => {
      if (off && !allowedWhileOff(action)) return;
      void conn.send(action, args);
    },
    [conn, off],
  );
  const ctx: Ctx = {
    s,
    send,
    can: (a) => s.caps.has(a),
    toast: (key) => showToast(t(key)),
  };
  const name = conn.agentName ?? s.hostName ?? t('computer');
  return (
    <Shell
      s={s}
      name={name}
      online={online}
      screenOff={off}
      blocked={off || !online}
      tab={tab}
      onTab={setTab}
      toast={toast}
      logs={logs && <LogPanel log={eventLog} onHide={() => setLogs(false)} />}
    >
      {tab === 'active' && <ActiveTab ctx={ctx} />}
      {tab === 'apps' && <AppsTab ctx={ctx} onOpened={() => setTab('active')} />}
      {tab === 'trackpad' && <TrackpadTab ctx={ctx} />}
      {tab === 'desktops' && <DesktopsTab ctx={ctx} />}
      {tab === 'control' && (
        <ControlTab
          ctx={ctx}
          name={name}
          logsOpen={logs}
          onToggleLogs={() => setLogs(!logs)}
          onForget={() => conn.forget()}
        />
      )}
    </Shell>
  );
}

export function App(props: { start: () => Session; pairing: boolean; host: string }) {
  const [session, setSession] = useState<Session | null>(() => (props.pairing ? null : props.start()));
  // A change of language on the computer redraws every screen.
  useSubscribe(locale, onLocale, []);
  const [logs, setLogs] = useState(false);
  const [showDone, setShowDone] = useState(false);
  const [everConnected, setEverConnected] = useState(false);
  const keyboard = useRef<HTMLInputElement>(null);
  const conn = session?.conn ?? null;
  const connState = useSubscribe(
    () => conn?.state ?? null,
    (cb) => conn?.onState(cb) ?? (() => {}),
    [conn],
  );
  useEffect(() => {
    if (connState === 'connected' && !everConnected) {
      setEverConnected(true);
      if (props.pairing) setShowDone(true);
    }
    if (connState === 'needsPairing') setEverConnected(false);
  }, [connState]);

  let page;
  if (!session || !conn) {
    const connect = () => {
      keyboard.current?.focus({ preventScroll: true });
      setSession(props.start());
    };
    page = <ConfirmScreen host={props.host} onConnect={connect} />;
  } else if (connState === 'awaitingApproval') {
    page = <CodeScreen onCode={(code) => conn.confirmCode(code)} />;
  } else if (showDone && connState === 'connected') {
    page = <DoneScreen onOpen={() => setShowDone(false)} />;
  } else if (connState === 'connected' || (everConnected && ['connecting', 'handshaking', 'offline'].includes(connState ?? ''))) {
    return (
      <div class="app">
        <Remote session={session} logs={logs} setLogs={setLogs} />
      </div>
    );
  } else {
    page = <StatusScreen state={connState ?? 'connecting'} error={conn.error} onRetry={() => conn.reconnect()} />;
  }
  return (
    <div class="app">
      <div class="page">{page}</div>
      <KeyboardHold pairing={props.pairing} state={connState} inputRef={keyboard} />
      {logs && <LogPanel log={eventLog} onHide={() => setLogs(false)} />}
      <div style={{ display: 'flex', justifyContent: 'center', padding: '8px 16px calc(8px + env(safe-area-inset-bottom))' }}>
        <button type="button" class="small-btn" onClick={() => setLogs(!logs)}>
          {logs ? t('hideLogs') : t('showLogs')}
        </button>
      </div>
    </div>
  );
}
