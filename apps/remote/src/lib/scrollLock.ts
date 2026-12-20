/**
 * Places where a finger may still move content: the volume slider, the list of running apps (there can be more than
 * fit), the log text and the pairing screens (the keyboard can cover them). Everything else fits the screen.
 */
export const SCROLLABLE = 'input[type="range"], .apps-grid, .logs pre, .sheet textarea, .pair';

interface Closest {
  closest: (selector: string) => unknown;
}

export function blocksTouchMove(target: Closest | null, fingers: number): boolean {
  if (fingers > 1) return true;
  return !target?.closest(SCROLLABLE);
}

/**
 * Safari on iOS still pans a page whose html and body have overflow: hidden (it scrolls to show or hide its own
 * bars, WebKit bugs 240859 and 299084), and it ignores user-scalable=no. Only cancelling the touch itself stops it.
 * Pointer events, which the trackpad uses, still arrive.
 */
export function lockPageScroll(doc: Pick<Document, 'addEventListener'>): void {
  const active = { passive: false };
  doc.addEventListener(
    'touchmove',
    (e: Event) => {
      const touch = e as TouchEvent;
      const target = touch.target instanceof Object && 'closest' in touch.target ? (touch.target as Closest) : null;
      if (blocksTouchMove(target, touch.touches.length)) e.preventDefault();
    },
    active,
  );
  doc.addEventListener('gesturestart', (e: Event) => e.preventDefault(), active);
}
