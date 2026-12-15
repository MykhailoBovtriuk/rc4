import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { throttle } from '../src/lib/throttle.ts';

describe('throttle', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('calls at once, then at most once per period with the last value', () => {
    const seen: number[] = [];
    const f = throttle((n: number) => seen.push(n), 100);
    f(1);
    f(2);
    f(3);
    expect(seen).toEqual([1]);
    vi.advanceTimersByTime(100);
    expect(seen).toEqual([1, 3]);
    vi.advanceTimersByTime(200);
    expect(seen).toEqual([1, 3]);
    f(4);
    expect(seen).toEqual([1, 3, 4]);
  });
});
