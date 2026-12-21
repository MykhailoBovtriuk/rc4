import { useEffect, useState } from 'preact/hooks';
import type { Settings as Values, Switch } from '../api.ts';
import { format, type Key } from '../i18n.ts';
import { updateSummary, updateSwitches } from '../logic.ts';
import type { Props } from './Settings.tsx';

const TEXT: Partial<Record<Switch, [Key, Key]>> = {
  autoUpdate: ['autoUpdate', 'autoUpdateHint'],
  betaUpdates: ['betaUpdates', 'betaUpdatesHint'],
};

/** One row that opens into the update switches and «Check for updates». */
export function Updates({ s, t, api, refresh }: Props) {
  const [open, setOpen] = useState(false);
  const [checking, setChecking] = useState(false);
  const set = (change: Partial<Values>) => void api.setSettings({ ...s.settings, ...change }).then(refresh);
  return (
    <div class="group">
      <button class="switch group-head" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span class="text">
          <span class="name">{t.updates}</span>
          <span class="hint">{updateSummary(s.settings, t)}</span>
        </span>
        <svg class="chevron" viewBox="0 0 16 16" aria-hidden="true">
          <path d="M6 3l5 5-5 5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>
      {open &&
        updateSwitches(s.settings).map((k) => (
          <button key={k} class="switch nested" role="switch" aria-checked={s.settings[k]} onClick={() => set({ [k]: !s.settings[k] })}>
            <span class="text">
              <span class="name">{t[TEXT[k]![0]]}</span>
              <span class="hint">{t[TEXT[k]![1]]}</span>
            </span>
            <span class="knob" aria-hidden="true" />
          </button>
        ))}
      {open && (
        <div class="group-foot">
          <button class="btn" onClick={() => setChecking(true)}>
            {t.checkUpdates}
          </button>
        </div>
      )}
      {checking && <CheckDialog {...{ s, t, api, refresh }} onClose={() => setChecking(false)} />}
    </div>
  );
}

type Result = { state: 'checking' } | { state: 'latest' } | { state: 'found'; version: string } | { state: 'failed' };

function CheckDialog({ s, t, api, refresh, onClose }: Props & { onClose: () => void }) {
  const [r, setR] = useState<Result>({ state: 'checking' });
  useEffect(() => {
    api.checkUpdates().then(
      (v) => {
        setR(v ? { state: 'found', version: v } : { state: 'latest' });
        refresh();
      },
      () => setR({ state: 'failed' }),
    );
  }, []);
  const show = () => {
    onClose();
    document.querySelector('.main')?.scrollTo({ top: 0, behavior: 'smooth' });
  };
  return (
    <div class="modal-back" role="presentation" onClick={onClose}>
      <div class="modal" role="dialog" aria-modal="true" aria-label={t.checkUpdates} onClick={(e) => e.stopPropagation()}>
        {r.state === 'checking' && <span class="wait">{t.checking}</span>}
        {r.state === 'latest' && <span class="ok">✓ {t.upToDate}</span>}
        {r.state === 'latest' && (
          <span class="hint">
            {t.version} {s.version}
          </span>
        )}
        {r.state === 'found' && <span class="name">{format(t, 'updateAvailable', { version: r.version })}</span>}
        {r.state === 'failed' && <span class="hint bad">{t.checkFailed}</span>}
        <div class="actions">
          {r.state === 'found' ? (
            <button class="btn primary" onClick={show}>
              {t.showUpdate}
            </button>
          ) : (
            <button class="btn" onClick={onClose}>
              {t.close}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
