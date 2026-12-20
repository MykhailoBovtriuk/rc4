import type { ActionName } from '@rc4/proto-ts';

/** Pixels scrolled on the computer per pixel the finger moves along the narrow strip. */
export const STRIP_GAIN = 3;

type Out = (action: ActionName, args?: object) => void;
type Raf = (cb: () => void) => void;

/**
 * The narrow strip on the right edge of the trackpad works like a scrollbar: a finger moving down scrolls down.
 * Only the first finger on it counts; movement is sent once per frame, keeping fractions between frames.
 */
export class ScrollStrip {
  private finger: { id: number; y: number } | null = null;
  private pending = 0;
  private carry = 0;
  private frameQueued = false;

  constructor(
    private readonly out: Out,
    private readonly raf: Raf = (cb) => requestAnimationFrame(cb),
  ) {}

  down(id: number, y: number): void {
    if (this.finger) return;
    this.finger = { id, y };
    this.carry = 0;
  }

  move(id: number, y: number): void {
    if (this.finger?.id !== id) return;
    this.pending += (y - this.finger.y) * STRIP_GAIN;
    this.finger.y = y;
    this.queueFrame();
  }

  up(id: number, y: number): void {
    if (this.finger?.id !== id) return;
    this.move(id, y);
    this.finger = null;
  }

  cancel(): void {
    this.finger = null;
    this.pending = 0;
  }

  private queueFrame(): void {
    if (this.frameQueued) return;
    this.frameQueued = true;
    this.raf(() => this.frame());
  }

  private frame(): void {
    this.frameQueued = false;
    const total = this.pending + this.carry;
    this.pending = 0;
    const dy = Math.round(total);
    this.carry = total - dy;
    if (dy) this.out('pointer.scroll', { dx: 0, dy });
  }
}
