import { useEffect, useState } from 'preact/hooks';
import type { Api, Status } from '../api.ts';
import { format, tableFor, type Table } from '../i18n.ts';
import { PhoneIcon, WifiIcon } from '../icons.tsx';
import { initialStep, nextStep, stepsFor, type Step } from '../logic.ts';
import { useStatus } from '../useStatus.ts';

export function Onboarding({ api }: { api: Api }) {
  const [step, setStep] = useState<Step | null>(null);
  const [s, refresh] = useStatus(api, step !== 'done');
  useEffect(() => {
    if (!s) return;
    setStep((cur) => (cur ? nextStep(cur, s) : initialStep(location.hash, s.os)));
  }, [s]);
  if (!s || !step) return null;
  const t = tableFor(s.lang, s.os);
  const steps = stepsFor(s.os);
  document.documentElement.lang = s.lang;
  const labels: Record<Step, string> = { access: t.stepAccess, phone: t.stepPhone, done: t.stepDone };
  const at = steps.indexOf(step);
  return (
    <div class="window">
      <nav class="side steps" aria-label={t.stepPhone}>
        <div class="brand">
          rc4 <span class="beta">{t.beta}</span>
        </div>
        {steps.map((id, i) => (
          <div key={id} class={`step${i === at ? ' current' : ''}${i <= at ? ' reached' : ''}`} aria-current={i === at ? 'step' : undefined}>
            <span class="no">{i < at ? '✓' : i + 1}</span>
            <span>{labels[id]}</span>
          </div>
        ))}
      </nav>
      <main class="main">
        {step === 'access' && <Access s={s} t={t} api={api} onNext={() => setStep('phone')} refresh={refresh} />}
        {step === 'phone' && <Phone s={s} t={t} api={api} refresh={refresh} />}
        {step === 'done' && <Done s={s} t={t} api={api} />}
      </main>
    </div>
  );
}

type Props = { s: Status; t: Table; api: Api };

function Access({ s, t, api, onNext, refresh }: Props & { onNext: () => void; refresh: () => void }) {
  const grant = (name: 'accessibility' | 'screen') => void api.openPermission(name).then(refresh);
  const rows = [
    { id: 'accessibility' as const, name: t.permAccessibility, required: true, why: t.permAccessibilityWhy, granted: s.perms.accessibility },
    { id: 'screen' as const, name: t.permScreen, required: false, why: t.permScreenWhy, granted: s.perms.screen },
  ];
  return (
    <div class="col">
      <div class="head">
        <h1>{t.accessTitle}</h1>
        <p class="body">{t.accessBody}</p>
      </div>
      {!s.perms.accessibility && <p class="hint-box">{t.accessStuck}</p>}
      {rows.map((r) => (
        <div key={r.id} class="row">
          <span class="text">
            <span class="name">
              {r.name} <span class={`tag ${r.required ? 'req' : 'opt'}`}>· {r.required ? t.required : t.optional}</span>
            </span>
            <span class="why">{r.why}</span>
          </span>
          {r.granted ? (
            <span class="ok">{t.granted}</span>
          ) : (
            <button class="btn" onClick={() => grant(r.id)}>
              {t.openSettings}
            </button>
          )}
        </div>
      ))}
      <div class="row">
        <span class="text">
          <span class="name">
            {t.permNetwork} <span class="tag req">· {t.required}</span>
          </span>
          <span class="why">{t.permNetworkWhy}</span>
        </span>
      </div>
      <div class="foot">
        <button class="btn primary big" onClick={onNext}>
          {t.next}
        </button>
      </div>
    </div>
  );
}

function Phone({ s, t, api, refresh }: Props & { refresh: () => void }) {
  return (
    <div class="pair">
      {s.pair && <div class="qr" role="img" aria-label={t.qrAlt} dangerouslySetInnerHTML={{ __html: s.pair.qrSvg }} />}
      <div class="info">
        <h1>{t.qrTitle}</h1>
        <p class="body">{t.qrBody}</p>
        <div class="addr">{s.address}</div>
        {s.asking ? (
          <div class="ask" role="alertdialog" aria-labelledby="ask-t">
            <span id="ask-t" class="title">
              {format(t, 'askTitle', { name: s.asking.name })}
            </span>
            <span class="body">{t.askBody}</span>
            <span class="digits" data-testid="code">
              {s.asking.code}
            </span>
            <span class="small">{t.askHint}</span>
          </div>
        ) : (
          <>
            <span class="small">
              {t.codeValid} ·{' '}
              <button class="link" onClick={() => void api.newCode().then(refresh)}>
                {t.newCode}
              </button>
            </span>
            <span class="wait" role="status">
              {t.waiting}
            </span>
          </>
        )}
      </div>
    </div>
  );
}

function Done({ s, t, api }: Props) {
  return (
    <div class="col">
      <h1>{t.doneTitle}</h1>
      <p class="body">{format(t, 'doneBody', { name: s.pairedName ?? '' })}</p>
      <div class="menubar" aria-hidden="true">
        <WifiIcon />
        <span class="me">
          <PhoneIcon />
        </span>
      </div>
      <div class="foot">
        <button class="btn primary big" onClick={() => void api.hideWindow()}>
          {t.hideWindow}
        </button>
      </div>
    </div>
  );
}
