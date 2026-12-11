import { t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import * as I from '../../shared/ui/icons.tsx';
import { VolumeCard } from '../../shared/ui/Volume.tsx';
import { Program } from './Program.tsx';

export function Player({ ctx }: { ctx: Ctx }) {
  const { s, send, can } = ctx;
  const np = s.nowPlaying;
  const playing = np?.playing ?? false;
  return (
    <>
      <VolumeCard ctx={ctx} />
      {np && (np.title || np.artist) && (
        <section class="card np" aria-label={t('nowPlaying')}>
          <div class="np-art">{np.artUrl ? <img src={np.artUrl} alt="" /> : <I.Note size={32} />}</div>
          <div class="np-text">
            <span class="np-label">{t('nowPlaying')}</span>
            {np.title && <span class="np-title">{np.title}</span>}
            {np.artist && <span class="np-artist">{np.artist}</span>}
          </div>
        </section>
      )}
      <section class="transport" aria-label={t('playback')}>
        {can('media.prev') && (
          <button type="button" class="round" aria-label={t('prevTrack')} onClick={() => send('media.prev')}>
            <I.Prev size={26} />
          </button>
        )}
        {can('media.playPause') && (
          <button
            type="button"
            class="round big"
            aria-label={playing ? t('pause') : t('play')}
            onClick={() => send('media.playPause')}
          >
            {playing ? <I.Pause /> : <I.Play />}
          </button>
        )}
        {can('media.next') && (
          <button type="button" class="round" aria-label={t('nextTrack')} onClick={() => send('media.next')}>
            <I.Next size={26} />
          </button>
        )}
      </section>
      <Program ctx={ctx} />
    </>
  );
}

