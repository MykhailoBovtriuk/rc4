import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { type Key, t } from '../../lib/i18n/index.ts';
import type { RemoteState } from '../../state.ts';
import { AppIcon, iconUrlFor } from './common.tsx';
import { Nav, TAB_TITLES, type Tab } from './Nav.tsx';

export type { Tab };

const TOAST_MS = 3000;

export function errorKey(e: NonNullable<RemoteState['error']>): Key {
  if (e.code === 'PERMISSION') return e.permission === 'paused' ? 'toastPaused' : 'toastPermission';
  if (e.code === 'UNSUPPORTED') return 'toastUnsupported';
  return 'toastFailed';
}

/** Shows each new message for 3 s; `seq` lets the same text show again. */
export function useToast(): [string | null, (text: string) => void] {
  const [toast, setToast] = useState<{ text: string; seq: number } | null>(null);
  useEffect(() => {
    if (!toast) return;
    const timer = setTimeout(() => setToast(null), TOAST_MS);
    return () => clearTimeout(timer);
  }, [toast]);
  return [toast?.text ?? null, (text) => setToast((old) => ({ text, seq: (old?.seq ?? 0) + 1 }))];
}

function Header({ s, name, online, tab }: { s: RemoteState; name: string; online: boolean; tab: Tab }) {
  const app = s.activeApp;
  return (
    <header class="top">
      <div class="top-text">
        <span class="status">
          <span class={online ? 'dot' : 'dot off'} />
          <span data-testid="computer-name">{name}</span>
          <span class="beta">{t('beta')}</span>
        </span>
        <div class="title">
          {tab === 'active' && app && <AppIcon name={app.name} iconUrl={iconUrlFor(s, app.appId)} />}
          <h1 class={tab === 'active' ? '' : 'section-title'} data-testid="title">
            {tab === 'active' ? (app?.name ?? t('computer')) : t(TAB_TITLES[tab])}
          </h1>
        </div>
      </div>
    </header>
  );
}

export function Shell(props: {
  s: RemoteState;
  name: string;
  online: boolean;
  screenOff: boolean;
  blocked: boolean;
  tab: Tab;
  onTab: (tab: Tab) => void;
  toast: string | null;
  logs: ComponentChildren;
  children: ComponentChildren;
}) {
  const { s, online, tab } = props;
  return (
    <>
      <Header s={s} name={props.name} online={online} tab={tab} />
      {!online && (
        <div class="bar" role="status">
          <span class="spin" />
          {t('statusReconnecting')}
        </div>
      )}
      {props.screenOff && (
        <div class="bar" role="status" data-testid="screen-off">
          {t('screenOffBar')}
        </div>
      )}
      <div class={props.blocked ? 'contents screen-off' : 'contents'}>{props.children}</div>
      {props.toast && (
        <div class="toast" role="status" data-testid="toast">
          {props.toast}
        </div>
      )}
      {props.logs}
      <Nav s={s} tab={tab} onTab={props.onTab} blocked={props.blocked} />
    </>
  );
}
