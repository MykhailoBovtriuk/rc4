import { describe, expect, it } from 'vitest';
import { nudge } from '../src/features/control/brightness.ts';

describe('nudge', () => {
  it('steps the level and keeps it within 0..1', () => {
    expect(nudge(0.5, 0.1)).toBe(0.6);
    expect(nudge(0.55, -0.1)).toBe(0.45);
    expect(nudge(0.95, 0.1)).toBe(1);
    expect(nudge(0.05, -0.1)).toBe(0);
  });
});
