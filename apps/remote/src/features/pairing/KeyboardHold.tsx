import type { RefObject } from 'preact';
import { t } from '../../lib/i18n/index.ts';
import type { ConnState } from '../../lib/transport/connection.ts';

const WAITING: (ConnState | null)[] = [null, 'connecting', 'handshaking', 'awaitingApproval'];

/**
 * Phones open the keyboard only for a focus made inside a tap, but the code field appears later, after the
 * handshake. This invisible field takes the focus on the Connect tap and the code field takes it over from here.
 * Once no code is expected it is gone, and the keyboard closes with it.
 */
export function KeyboardHold(props: {
  pairing: boolean;
  state: ConnState | null;
  inputRef: RefObject<HTMLInputElement | null>;
}) {
  const { pairing, state, inputRef } = props;
  if (!pairing || !WAITING.includes(state)) return null;
  return (
    <input
      ref={inputRef}
      class="keyboard-hold"
      type="text"
      inputMode="numeric"
      autoComplete="off"
      tabIndex={-1}
      aria-label={t('statusConnecting')}
    />
  );
}
