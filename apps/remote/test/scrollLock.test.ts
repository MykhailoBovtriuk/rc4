import { describe, expect, it, vi } from 'vitest';
import { SCROLLABLE, blocksTouchMove, lockPageScroll } from '../src/lib/scrollLock.ts';

const target = (scrollable: boolean) => ({ closest: (sel: string) => (scrollable && sel === SCROLLABLE ? {} : null) });

describe('scrollLock', () => {
  it('blocks a one-finger drag anywhere but in places meant to scroll', () => {
    expect(blocksTouchMove(target(false), 1)).toBe(true);
    expect(blocksTouchMove(target(true), 1)).toBe(false);
    expect(blocksTouchMove(null, 1)).toBe(true);
  });

  it('lets the list of running apps scroll', () => {
    expect(SCROLLABLE).toContain('.apps-grid');
  });

  it('always blocks a pinch', () => {
    expect(blocksTouchMove(target(true), 2)).toBe(true);
  });

  it('listens actively, so Safari cannot pan the page', () => {
    const add = vi.fn();
    lockPageScroll({ addEventListener: add });
    const kinds = add.mock.calls.map((c) => [c[0], c[2]]);
    expect(kinds).toContainEqual(['touchmove', { passive: false }]);
    expect(kinds).toContainEqual(['gesturestart', { passive: false }]);
    const onMove = add.mock.calls.find((c) => c[0] === 'touchmove')![1] as (e: object) => void;
    const e = { target: target(false), touches: { length: 1 }, preventDefault: vi.fn() };
    onMove(e);
    expect(e.preventDefault).toHaveBeenCalled();
  });
});
