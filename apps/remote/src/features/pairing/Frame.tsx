import type { ComponentChildren } from 'preact';
import { t } from '../../lib/i18n/index.ts';
import * as I from '../../shared/ui/icons.tsx';

export function Frame({ children, center }: { children: ComponentChildren; center?: boolean }) {
  return (
    <div class="pair">
      <div class="brand">
        <span class="brand-mark">
          <I.Pointer size={20} />
        </span>
        <span>rc4</span>
        <span class="beta">{t('beta')}</span>
      </div>
      <div class={center ? 'pair-body center' : 'pair-body'}>{children}</div>
    </div>
  );
}
