import type { ComponentChildren } from 'preact';
import { t } from '../../lib/i18n/index.ts';

export function Dialog(props: {
  title: string;
  body: string;
  confirm: string;
  onConfirm: () => void;
  onCancel: () => void;
  extra?: ComponentChildren;
}) {
  return (
    <div class="dialog-bg" onClick={props.onCancel}>
      <div class="dialog" role="alertdialog" aria-label={props.title} onClick={(e) => e.stopPropagation()}>
        <h2>{props.title}</h2>
        <p>{props.body}</p>
        {props.extra}
        <button type="button" class="btn" onClick={props.onConfirm}>
          {props.confirm}
        </button>
        <button type="button" class="link-btn" onClick={props.onCancel}>
          {t('cancel')}
        </button>
      </div>
    </div>
  );
}
