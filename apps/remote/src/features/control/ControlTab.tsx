import { useState } from 'preact/hooks';
import { t } from '../../lib/i18n/index.ts';
import type { Ctx } from '../../shared/ui/common.tsx';
import * as I from '../../shared/ui/icons.tsx';
import { Dialog } from '../../shared/ui/Dialog.tsx';
import { VolumeCard } from '../../shared/ui/Volume.tsx';
import { BrightnessCard } from './Brightness.tsx';
import { PowerRows, type Run } from './PowerRows.tsx';

function SleepDialog({ can, run, close }: { can: Ctx['can']; run: Run; close: () => void }) {
  return (
    <Dialog
      title={t('sleepAskTitle')}
      body={t('sleepAskBody')}
      confirm={t('sleepConfirm')}
      onConfirm={() => {
        close();
        run('power.sleep', 'toastSleep', { confirm: true });
      }}
      onCancel={close}
      extra={
        can('power.screenOff') && (
          <button
            type="button"
            class="btn accent"
            onClick={() => {
              close();
              run('power.screenOff', 'toastScreenOff');
            }}
          >
            {t('screenOff')}
          </button>
        )
      }
    />
  );
}

export function ControlTab(props: {
  ctx: Ctx;
  name: string;
  logsOpen: boolean;
  onToggleLogs: () => void;
  onForget: () => void;
}) {
  const { ctx, name } = props;
  const { send, can, toast } = ctx;
  const [ask, setAsk] = useState<'sleep' | 'forget' | null>(null);
  const run: Run = (action, done, args) => {
    send(action, args);
    toast(done);
  };

  return (
    <div class="main">
      <VolumeCard ctx={ctx} />
      <BrightnessCard ctx={ctx} />
      <PowerRows can={can} run={run} onSleep={() => setAsk('sleep')} />
      <div class="control-foot">
        <button type="button" class="small-btn" data-keep onClick={props.onToggleLogs}>
          {props.logsOpen ? t('hideLogs') : t('showLogs')}
        </button>
        <button type="button" class="link-btn" data-keep onClick={() => setAsk('forget')}>
          <I.Leave size={20} />
          <span>{t('disconnect', { name })}</span>
        </button>
      </div>
      {ask === 'sleep' && <SleepDialog can={can} run={run} close={() => setAsk(null)} />}
      {ask === 'forget' && (
        <Dialog
          title={t('disconnectAskTitle', { name })}
          body={t('disconnectAskBody')}
          confirm={t('disconnectConfirm')}
          onConfirm={props.onForget}
          onCancel={() => setAsk(null)}
        />
      )}
    </div>
  );
}
