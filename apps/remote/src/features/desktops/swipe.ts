export const SWIPE_MIN_PX = 60;
export const SWIPE_MAX_MS = 600;

export function swipeDirection(dx: number, dy: number, ms: number): 'left' | 'right' | null {
  if (ms > SWIPE_MAX_MS || Math.abs(dx) < SWIPE_MIN_PX || Math.abs(dx) <= 2 * Math.abs(dy)) return null;
  return dx < 0 ? 'left' : 'right';
}
