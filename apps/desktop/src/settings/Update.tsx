import type { Api, Update } from '../api.ts';
import { format, type Table } from '../i18n.ts';
import { percent } from '../logic.ts';

type Props = { u: Update; current: string; t: Table; api: Api; refresh: () => void };

/** The offer of a newer version with what changed, then its download and install as a bar. */
export function UpdateCard(p: Props) {
  return p.u.phase === 'downloading' || p.u.phase === 'installing' ? <Running {...p} /> : <Offer {...p} />;
}

function Running({ u, t }: Props) {
  const value = u.phase === 'downloading' ? percent(u.done, u.total) : 100;
  const label = format(t, u.phase === 'downloading' ? 'updateDownloading' : 'updateInstalling', { version: u.version });
  return (
    <div class="update" role="status">
      <span class="head">
        <span class="name">{label}</span>
        {value !== null && <span class="pct">{value}%</span>}
      </span>
      <span class="bar" role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={value ?? undefined}>
        <span class={value === null ? 'fill unknown' : 'fill'} style={value === null ? undefined : { width: `${value}%` }} />
      </span>
    </div>
  );
}

function Offer({ u, current, t, api, refresh }: Props) {
  const failed = u.phase === 'failed';
  return (
    <div class="update">
      <span class="name">{format(t, 'updateAvailable', { version: u.version })}</span>
      <span class={failed ? 'hint bad' : 'hint'}>{failed ? t.updateFailed : format(t, 'updateHint', { current })}</span>
      <div class="notes" tabIndex={0} aria-label={t.updateNews}>
        <span class="title">{t.updateNews}</span>
        {u.notes.length > 0 && (
          <ul>
            {u.notes.map((n, i) => (
              <li key={i}>{n}</li>
            ))}
          </ul>
        )}
        <button class="link" onClick={() => void api.openReleasePage()}>
          {t.updateAll} ↗
        </button>
      </div>
      <div class="actions">
        <button class="btn" onClick={() => void api.skipUpdate().then(refresh)}>
          {t.updateSkip}
        </button>
        <button class="btn primary" onClick={() => void api.installUpdate().then(refresh)}>
          {failed ? t.updateRetry : t.updateButton}
        </button>
      </div>
    </div>
  );
}
