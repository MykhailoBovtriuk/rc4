import { useMemo, useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import { throttle } from '../../lib/throttle.ts';
import type { Ctx } from './common.tsx';
import { Mute, VolDown, VolUp } from './icons.tsx';

const STEP = 0.05;

function useVolume(ctx: Ctx) {
  const { s, send, can } = ctx;
  const [dragging, setDragging] = useState<number | null>(null);
  const setLevel = useMemo(() => throttle((v: number) => send('volume.set', { level: v / 100 }), 120), [send]);
  const level = dragging ?? Math.round((s.volume?.level ?? 0) * 100);
  const muted = s.volume?.muted ?? false;
  const slider = can('volume.set') ? (
    <input
      id="volume"
      class="slider"
      type="range"
      min="0"
      max="100"
      value={level}
      aria-label={t('volume')}
      onInput={(e) => {
        const v = Number((e.target as HTMLInputElement).value);
        setDragging(v);
        setLevel(v);
      }}
      onChange={(e) => {
        send('volume.set', { level: Number((e.target as HTMLInputElement).value) / 100 });
        setDragging(null);
      }}
    />
  ) : null;
  const down = can('volume.step') ? (
    <button type="button" class="sq" aria-label={t('quieter')} onClick={() => send('volume.step', { delta: -STEP })}>
      <VolDown size={26} />
    </button>
  ) : null;
  const up = can('volume.step') ? (
    <button type="button" class="sq" aria-label={t('louder')} onClick={() => send('volume.step', { delta: STEP })}>
      <VolUp size={26} />
    </button>
  ) : null;
  const mute = can('volume.mute') ? (
    <button
      type="button"
      class={muted ? 'sq on' : 'sq'}
      aria-label={muted ? t('unmute') : t('mute')}
      aria-pressed={muted}
      onClick={() => send('volume.mute', { muted: !muted })}
    >
      <Mute size={26} />
    </button>
  ) : null;
  const any = slider || down || mute;
  return { level, muted, slider, down, up, mute, any };
}

export function VolumeCard({ ctx }: { ctx: Ctx }) {
  const v = useVolume(ctx);
  if (!v.any) return null;
  return (
    <section class="card vol-card" aria-label={t('volume')}>
      <div class="vol-head">
        <label for="volume">{t('volume')}</label>
        <span data-testid="volume-text">{v.muted ? t('muted') : `${v.level}%`}</span>
      </div>
      {v.slider}
      <div class="grid3">
        {v.down}
        {v.mute}
        {v.up}
      </div>
    </section>
  );
}

export function VolumeRow({ ctx }: { ctx: Ctx }) {
  const v = useVolume(ctx);
  if (!v.any) return null;
  return (
    <section class="card vol-row" aria-label={t('volume')}>
      {v.down}
      {v.slider ?? <span style={{ flex: 1 }} />}
      {v.up}
    </section>
  );
}
