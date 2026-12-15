import { describe, expect, it } from 'vitest';
import { allowedWhileOff, initialState, screenOff } from '../src/state.ts';

describe('screenOff', () => {
  it('is off when the display sleeps or the session is locked', () => {
    expect(screenOff(initialState)).toBe(false);
    expect(screenOff({ ...initialState, power: { locked: false, screenOn: true } })).toBe(false);
    expect(screenOff({ ...initialState, power: { locked: false, screenOn: false } })).toBe(true);
    expect(screenOff({ ...initialState, power: { locked: true, screenOn: true } })).toBe(true);
  });

  it('leaves only waking, turning off and forgetting', () => {
    expect(allowedWhileOff('power.wake')).toBe(true);
    expect(allowedWhileOff('power.screenOff')).toBe(true);
    expect(allowedWhileOff('session.forget')).toBe(true);
    expect(allowedWhileOff('volume.step')).toBe(false);
    expect(allowedWhileOff('pointer.move')).toBe(false);
  });
});
