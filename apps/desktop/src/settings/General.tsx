import type { Settings as Values, Switch } from '../api.ts';
import { LANGUAGES, themes, type Key } from '../i18n.ts';
import { generalSwitches } from '../logic.ts';
import { Picker } from './Picker.tsx';
import type { Props } from './Settings.tsx';
import { UpdateCard } from './Update.tsx';
import { Updates } from './Updates.tsx';

const SWITCH_TEXT: Partial<Record<Switch, [Key, Key]>> = {
  autostart: ['autostart', 'autostartHint'],
  showInDock: ['showInDock', 'showInDockHint'],
  notifyOnConnect: ['notify', 'notifyHint'],
  naturalScroll: ['naturalScroll', 'naturalScrollHint'],
};

export function General({ s, t, api, refresh }: Props) {
  const rows = generalSwitches(s.os).map((k) => [k, ...SWITCH_TEXT[k]!] as const);
  const set = (change: Partial<Values>) => void api.setSettings({ ...s.settings, ...change }).then(refresh);
  return (
    <div class="gap6">
      <h1 style={{ marginBottom: '8px' }}>{t.general}</h1>
      {s.update && <UpdateCard u={s.update} current={s.version} t={t} api={api} refresh={refresh} />}
      <Picker name="language" label={t.language} options={LANGUAGES} value={s.settings.language} languages onPick={(language) => set({ language })} />
      <Picker name="theme" label={t.theme} options={themes(t)} value={s.settings.theme} onPick={(theme) => set({ theme })} />
      {rows.map(([k, label, hint]) => (
        <button key={k} class="switch" role="switch" aria-checked={s.settings[k]} onClick={() => set({ [k]: !s.settings[k] })}>
          <span class="text">
            <span class="name">{t[label]}</span>
            <span class="hint">{t[hint]}</span>
          </span>
          <span class="knob" aria-hidden="true" />
        </button>
      ))}
      <Updates s={s} t={t} api={api} refresh={refresh} />
      <div class="kv">
        <span>{t.address}</span>
        <span class="addr">{s.address}</span>
      </div>
      <div class="kv">
        <span>{t.version}</span>
        <span class="addr" data-testid="version">
          {s.version}
        </span>
      </div>
      <div class="kv logs">
        <span class="text">
          <span>{t.logs}</span>
          <span class="path" data-testid="log-path">
            {s.logPath}
          </span>
        </span>
        <button class="btn" onClick={() => void api.openLogs()}>
          {t.crashOpenLogs}
        </button>
      </div>
    </div>
  );
}
