import { describe, expect, it } from 'vitest';
import { swipeDirection } from '../src/features/desktops/swipe.ts';

describe('swipeDirection', () => {
  it('reads a quick horizontal swipe', () => {
    expect(swipeDirection(-80, 10, 200)).toBe('left');
    expect(swipeDirection(80, -10, 200)).toBe('right');
  });

  it('ignores short, slow or mostly vertical moves', () => {
    expect(swipeDirection(-59, 0, 200)).toBeNull();
    expect(swipeDirection(-80, 0, 601)).toBeNull();
    expect(swipeDirection(-80, 41, 200)).toBeNull();
  });
});
