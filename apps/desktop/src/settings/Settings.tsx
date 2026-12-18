import { useState } from 'preact/hooks';
import type { Api, Settings as Values, Status, Switch } from '../api.ts';
import { LANGUAGES, tableFor, themes, type Key, type Table } from '../i18n.ts';
import { deviceMeta, generalSwitches } from '../logic.ts';
import { useStatus } from '../useStatus.ts';
import { Picker } from './Picker.tsx';

type Section = 'devices' | 'general' | 'perms' | 'unlock';
const SECTIONS: [Section, Key][] = [
  ['devices', 'secDevices'],
  ['general', 'secGeneral'],
  ['perms', 'secPerms'],
  ['unlock', 'secUnlock'],
];

/** Windows grants input without asking, and unlock is a macOS-only plan. */
const MAC_ONLY: Section[] = ['perms', 'unlock'];

export function Settings({ api }: { api: Api }) {
  const [sec, setSec] = useState<Section>('devices');
  const [s, refresh] = useStatus(api, false);
  if (!s) return null;
  const t = tableFor(s.lang, s.os);
  const sections = SECTIONS.filter(([id]) => s.os === 'macos' || !MAC_ONLY.includes(id));
  document.documentElement.lang = s.lang;
  return (
    <div class="window">
      <nav class="side sections" aria-label={t.settingsTitle}>
        <div class="brand">
          rc4 <span class="beta">{t.beta}</span>
        </div>
        {sections.map(([id, key]) => (
          <button key={id} class={`sec${id === sec ? ' current' : ''}`} aria-current={id === sec ? 'page' : undefined} onClick={() => setSec(id)}>
            {t[key]}
          </button>
        ))}
      </nav>
      <main class="main settings">
        {sec === 'devices' && <Devices s={s} t={t} api={api} refresh={refresh} />}
        {sec === 'general' && <General s={s} t={t} api={api} refresh={refresh} />}
        {sec === 'perms' && <Perms s={s} t={t} api={api} refresh={refresh} />}
        {sec === 'unlock' && <Unlock t={t} />}
      </main>
    </div>
  );
}

type Props = { s: Status; t: Table; api: Api; refresh: () => void };

export function Devices({ s, t, api, refresh }: Props) {
  const now = Date.now();
  return (
    <div class="col" style={{ gap: '14px' }}>
      <div class="titlebar">
        <h1>{t.secDevices}</h1>
        <button class="btn primary" onClick={() => void api.pairPhone()}>
          {t.pairPhone}
        </button>
      </div>
      {s.devices.map((d) => (
        <div key={d.key} class="row" data-testid="device">
          <span class="text">
            <span class="name">{d.name}</span>
            <span class="why">{deviceMeta(d, now, t, s.lang)}</span>
          </span>
          <button class="btn danger" onClick={() => void api.revoke(d.key).then(refresh)}>
            {t.revoke}
          </button>
        </div>
      ))}
      {s.devices.length === 0 && <p class="body muted">{t.noDevices}</p>}
    </div>
  );
}

const SWITCH_TEXT: Record<Switch, [Key, Key]> = {
  autostart: ['autostart', 'autostartHint'],
  showInDock: ['showInDock', 'showInDockHint'],
  notifyOnConnect: ['notify', 'notifyHint'],
  naturalScroll: ['naturalScroll', 'naturalScrollHint'],
  autoUpdate: ['autoUpdate', 'autoUpdateHint'],
  betaUpdates: ['betaUpdates', 'betaUpdatesHint'],
};

function General({ s, t, api, refresh }: Props) {
  const rows = generalSwitches(s.os, s.settings).map((k) => [k, ...SWITCH_TEXT[k]] as const);
  const set = (change: Partial<Values>) => void api.setSettings({ ...s.settings, ...change }).then(refresh);
  return (
    <div class="gap6">
      <h1 style={{ marginBottom: '8px' }}>{t.general}</h1>
      <Picker name="language" label={t.language} options={LANGUAGES} value={s.settings.language} languages onPick={(language) => set({ language })} />
      <Picker name="theme" label={t.theme} options={themes(t)} value={s.settings.theme} onPick={(theme) => set({ theme })} />
      {rows.map(([k, label, hint]) => (
        <button key={k} class={`switch${k === 'betaUpdates' ? ' nested' : ''}`} role="switch" aria-checked={s.settings[k]} onClick={() => set({ [k]: !s.settings[k] })}>
          <span class="text">
            <span class="name">{t[label]}</span>
            <span class="hint">{t[hint]}</span>
          </span>
          <span class="knob" aria-hidden="true" />
        </button>
      ))}
      <div class="kv">
        <span>{t.address}</span>
        <span class="addr">{s.address}</span>
      </div>
    </div>
  );
}

function Perms({ s, t, api, refresh }: Props) {
  const grant = (name: 'accessibility' | 'screen') => void api.openPermission(name).then(refresh);
  const state = (granted: boolean, name: 'accessibility' | 'screen') =>
    granted ? (
      <span class="ok">{t.granted}</span>
    ) : (
      <button class="btn" onClick={() => grant(name)}>
        {t.grant}
      </button>
    );
  return (
    <div class="gap10">
      <h1 style={{ marginBottom: '4px' }}>{t.permsTitle}</h1>
      <div class="perm">
        <span>{t.permAccessibility}</span>
        {state(s.perms.accessibility, 'accessibility')}
      </div>
      <div class="perm">
        <span>{t.permNetwork}</span>
        <span class="small">{t.permNetworkWhy}</span>
      </div>
      <div class="perm">
        <span>
          {t.permScreen} <span class="muted">· {t.forWindowNames}</span>
        </span>
        {state(s.perms.screen, 'screen')}
      </div>
    </div>
  );
}

function Unlock({ t }: { t: Table }) {
  return (
    <div class="col" style={{ gap: '12px' }}>
      <h1>{t.unlockTitle}</h1>
      <p class="body">{t.unlockBody}</p>
      <div class="dashed">{t.unlockLater}</div>
    </div>
  );
}
