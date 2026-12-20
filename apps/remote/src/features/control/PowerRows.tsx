import type { ActionName } from '@rc4/proto-ts';
import type { ComponentChildren } from 'preact';
import { type Key, t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import * as I from '../../shared/ui/icons.tsx';

export type Run = (action: ActionName, done: Key, args?: object) => void;

function Row(props: { icon: ComponentChildren; title: string; sub: string; keep?: boolean; onClick: () => void }) {
  return (
    <button type="button" class="row-btn" data-keep={props.keep ? '' : undefined} onClick={props.onClick}>
      <span class="badge">{props.icon}</span>
      <span class="lines">
        <span>{props.title}</span>
        <span>{props.sub}</span>
      </span>
    </button>
  );
}

export function PowerRows({ can, run, onSleep }: { can: Ctx['can']; run: Run; onSleep: () => void }) {
  return (
    <div class="power">
      {can('power.wake') && (
        <Row
          icon={<I.Sun size={24} />}
          title={t('wake')}
          sub={t('wakeSub')}
          keep
          onClick={() => run('power.wake', 'toastWake')}
        />
      )}
      {can('power.screenOff') && (
        <Row
          icon={<I.ScreenOff size={24} />}
          keep
          title={t('screenOff')}
          sub={t('screenOffSub')}
          onClick={() => run('power.screenOff', 'toastScreenOff')}
        />
      )}
      {can('power.lock') && (
        <Row icon={<I.Lock size={24} />} title={t('lock')} sub={t('lockSub')} onClick={() => run('power.lock', 'toastLocked')} />
      )}
      {can('power.sleep') && <Row icon={<I.Moon size={24} />} title={t('sleep')} sub={t('sleepSub')} onClick={onSleep} />}
    </div>
  );
}
