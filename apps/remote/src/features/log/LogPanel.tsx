import { useEffect, useRef, useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import type { EventLog } from '../../lib/log.ts';

const time = (ms: number) => new Date(ms).toISOString().slice(11, 23);

/** Returns false when the system share sheet is unavailable (plain http) and the CSV must be shown. */
async function shareCsv(log: EventLog): Promise<boolean> {
  const name = `rc4-log-${new Date().toISOString().replace(/[:.]/g, '-')}.csv`;
  const file = new File([log.toCsv()], name, { type: 'text/csv' });
  if (!navigator.canShare?.({ files: [file] })) return false;
  try {
    await navigator.share({ files: [file] });
  } catch {
    // The user closed the share sheet.
  }
  return true;
}

function CsvView({ csv, onClose }: { csv: string; onClose: () => void }) {
  const area = useRef<HTMLTextAreaElement>(null);
  const [copied, setCopied] = useState(false);
  const copy = () => {
    const el = area.current;
    if (!el) return;
    el.focus();
    el.setSelectionRange(0, el.value.length);
    // navigator.clipboard needs a secure context; execCommand still works on plain http.
    setCopied(document.execCommand('copy'));
  };
  return (
    <div class="sheet" data-testid="csv-view">
      <textarea ref={area} readOnly value={csv} />
      <div class="row">
        <button type="button" class="small" onClick={copy}>
          {copied ? 'Copied' : 'Copy'}
        </button>
        <button type="button" class="small" onClick={onClose}>
          Close
        </button>
      </div>
    </div>
  );
}

export function LogPanel({ log, onHide }: { log: EventLog; onHide: () => void }) {
  const [entries, setEntries] = useState(log.entries);
  const [csv, setCsv] = useState<string | null>(null);
  const body = useRef<HTMLPreElement>(null);
  useEffect(() => log.subscribe(() => setEntries(log.entries)), [log]);
  useEffect(() => {
    if (body.current) body.current.scrollTop = body.current.scrollHeight;
  }, [entries]);
  return (
    <section class="logs" data-testid="logs">
      <header>
        <button type="button" class="small" onClick={onHide}>
          {t('hideLogs')}
        </button>
        <span>Logs · {entries.length}</span>
        <button
          type="button"
          class="small"
          onClick={() => void shareCsv(log).then((shared) => shared || setCsv(log.toCsv()))}
        >
          Export CSV
        </button>
      </header>
      <pre ref={body}>
        {entries.map((e) => `${time(e.time)} ${e.level.padEnd(5)} ${e.message}`).join('\n')}
      </pre>
      {csv !== null && <CsvView csv={csv} onClose={() => setCsv(null)} />}
    </section>
  );
}
