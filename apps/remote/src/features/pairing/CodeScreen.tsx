import { useEffect, useRef, useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import { Frame } from './Frame.tsx';

export function CodeScreen({ onCode }: { onCode: (code: string) => boolean }) {
  const [value, setValue] = useState('');
  const [wrong, setWrong] = useState(false);
  const [sent, setSent] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => input.current?.focus(), []);
  const change = (raw: string) => {
    const digits = raw.replace(/\D/g, '').slice(0, 4);
    setValue(digits);
    if (digits.length > 0) setWrong(false);
    if (digits.length < 4) return;
    if (onCode(digits)) {
      setSent(true);
    } else {
      setWrong(true);
      setValue('');
    }
  };
  return (
    <Frame center>
      <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
        <h1>{t('codeTitle')}</h1>
        <p>{t('codeBody')}</p>
      </div>
      <label class="digits" data-testid="code-boxes">
        {[0, 1, 2, 3].map((i) => (
          <span key={i} aria-hidden="true" class={i === value.length && !sent ? 'cur' : ''}>
            {value[i] ?? ''}
          </span>
        ))}
        <input
          ref={input}
          class="code-input"
          type="text"
          inputMode="numeric"
          autoComplete="one-time-code"
          pattern="[0-9]*"
          maxLength={4}
          aria-label={t('codeLabel')}
          value={value}
          disabled={sent}
          onInput={(e) => change((e.target as HTMLInputElement).value)}
        />
      </label>
      {wrong && (
        <p role="alert" class="code-wrong">
          {t('codeWrong')}
        </p>
      )}
      {sent && (
        <p class="wait" role="status">
          <span class="spin" />
          {t('waitingApproval')}
        </p>
      )}
    </Frame>
  );
}
