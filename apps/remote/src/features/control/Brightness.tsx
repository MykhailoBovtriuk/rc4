import { useMemo, useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import { throttle } from '../../lib/throttle.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import { Sun } from '../../shared/ui/icons.tsx';
import { nudge } from './brightness.ts';

const STEP = 0.1;

/** Built-in screen only; hidden where the computer reports no brightness it can set. */
export function BrightnessCard({ ctx }: { ctx: Ctx }) {
  const { s, send, can } = ctx;
  const [dragging, setDragging] = useState<number | null>(null);
  const setLevel = useMemo(() => throttle((v: number) => send('brightness.set', { level: v / 100 }), 120), [send]);
  if (!can('brightness.set') || !s.brightness) return null;
  const current = s.brightness.level;
  const level = dragging ?? Math.round(current * 100);
  const step = (delta: number) => send('brightness.set', { level: nudge(current, delta) });
  return (
    <section class="card bri-card" aria-label={t('brightness')}>
      <div class="vol-head">
        <label for="brightness">{t('brightness')}</label>
        <span data-testid="brightness-text">{`${level}%`}</span>
      </div>
      <div class="bri-row">
        <button type="button" class="sq" aria-label={t('dimmer')} onClick={() => step(-STEP)}>
          <Sun size={18} />
        </button>
        <input
          id="brightness"
          class="slider"
          type="range"
          min="0"
          max="100"
          value={level}
          aria-label={t('brightness')}
          onInput={(e) => {
            const v = Number((e.target as HTMLInputElement).value);
            setDragging(v);
            setLevel(v);
          }}
          onChange={(e) => {
            send('brightness.set', { level: Number((e.target as HTMLInputElement).value) / 100 });
            setDragging(null);
          }}
        />
        <button type="button" class="sq" aria-label={t('brighter')} onClick={() => step(STEP)}>
          <Sun size={26} />
        </button>
      </div>
    </section>
  );
}
