import type { ComponentChildren } from 'preact';
import { type Key, t } from '../../lib/i18n/index.ts';
import type { RemoteState } from '../../state.ts';
import { AppIcon, iconUrlFor } from './common.tsx';
import * as I from './icons.tsx';

export type Tab = 'active' | 'apps' | 'trackpad' | 'desktops' | 'control';

export const TAB_TITLES: Record<Exclude<Tab, 'active'>, Key> = {
  apps: 'tabApps',
  trackpad: 'tabTrackpad',
  desktops: 'tabDesktops',
  control: 'tabControl',
};

export function Nav(props: { s: RemoteState; tab: Tab; onTab: (tab: Tab) => void; blocked: boolean }) {
  const { s, tab, onTab, blocked } = props;
  const app = s.activeApp;
  const appName = app?.name ?? t('computer');
  const navItem = (id: Exclude<Tab, 'active'>, icon: ComponentChildren) => (
    <button
      type="button"
      aria-current={tab === id ? 'page' : undefined}
      disabled={blocked && id !== 'control'}
      onClick={() => onTab(id)}
    >
      {icon}
      <span class="label">{t(TAB_TITLES[id])}</span>
    </button>
  );
  return (
    <nav class={blocked ? 'nav screen-off' : 'nav'} aria-label={t('sections')}>
      <button
        type="button"
        aria-current={tab === 'active' ? 'page' : undefined}
        aria-label={t('openApp', { name: appName })}
        disabled={blocked}
        onClick={() => onTab('active')}
      >
        {app ? <AppIcon name={app.name} iconUrl={iconUrlFor(s, app.appId)} size={24} /> : <I.Monitor />}
        <span class="label">{appName}</span>
      </button>
      {navItem('apps', <I.Grid />)}
      {navItem('trackpad', <I.Trackpad />)}
      {navItem('desktops', <I.Desktops />)}
      {navItem('control', <I.Power />)}
    </nav>
  );
}
