import type { ActionName } from '@rc4/proto-ts';

export const TAP_MAX_MS = 180;
export const TAP_MAX_PX = 8;
export const INERTIA_MS = 300;
const GAIN = 1.6;
const FAST_GAIN = 2.2;
const FAST_STEP_PX = 12;
const VELOCITY_WINDOW_MS = 100;
const MIN_FLICK_PX_PER_MS = 0.1;

type Out = (action: ActionName, args?: object) => void;
type Raf = (cb: () => void) => void;

interface Touch {
  x: number;
  y: number;
  startX: number;
  startY: number;
}

export class TrackpadGesture {
  private touches = new Map<number, Touch>();
  private startedAt = 0;
  private maxTouches = 0;
  private travel = 0;
  private pending = { x: 0, y: 0 };
  private scroll = { x: 0, y: 0 };
  private carry = { x: 0, y: 0 };
  private samples: { t: number; x: number; y: number }[] = [];
  private frameQueued = false;
  private inertia: { vx: number; vy: number; start: number; last: number } | null = null;

  constructor(
    private readonly out: Out,
    private readonly now: () => number = () => performance.now(),
    private readonly raf: Raf = (cb) => requestAnimationFrame(cb),
  ) {}

  down(id: number, x: number, y: number): void {
    this.inertia = null;
    if (this.touches.size === 0) {
      this.startedAt = this.now();
      this.maxTouches = 0;
      this.travel = 0;
      this.samples = [];
      this.carry = { x: 0, y: 0 };
    }
    this.touches.set(id, { x, y, startX: x, startY: y });
    this.maxTouches = Math.max(this.maxTouches, this.touches.size);
  }

  move(id: number, x: number, y: number): void {
    const t = this.touches.get(id);
    if (!t) return;
    const dx = x - t.x;
    const dy = y - t.y;
    t.x = x;
    t.y = y;
    this.travel = Math.max(this.travel, Math.hypot(x - t.startX, y - t.startY));
    if (this.maxTouches === 1) {
      this.pending.x += dx;
      this.pending.y += dy;
    } else if (this.touches.size >= 2) {
      const share = 1 / this.touches.size;
      this.scroll.x -= dx * share;
      this.scroll.y -= dy * share;
      this.samples.push({ t: this.now(), x: -dx * share, y: -dy * share });
    }
    this.queueFrame();
  }

  up(id: number, x: number, y: number): void {
    if (!this.touches.has(id)) return;
    this.move(id, x, y);
    this.touches.delete(id);
    if (this.touches.size > 0) return;
    const quick = this.now() - this.startedAt < TAP_MAX_MS && this.travel < TAP_MAX_PX;
    if (quick) {
      this.pending = { x: 0, y: 0 };
      this.scroll = { x: 0, y: 0 };
      this.out('pointer.click', { button: this.maxTouches >= 2 ? 'right' : 'left', count: 1 });
      return;
    }
    if (this.maxTouches >= 2) this.startInertia();
  }

  cancel(): void {
    this.touches.clear();
    this.inertia = null;
    this.pending = { x: 0, y: 0 };
    this.scroll = { x: 0, y: 0 };
  }

  private startInertia(): void {
    const now = this.now();
    const recent = this.samples.filter((s) => now - s.t <= VELOCITY_WINDOW_MS);
    if (recent.length === 0) return;
    const span = Math.max(16, now - recent[0]!.t);
    const vx = recent.reduce((a, s) => a + s.x, 0) / span;
    const vy = recent.reduce((a, s) => a + s.y, 0) / span;
    if (Math.hypot(vx, vy) < MIN_FLICK_PX_PER_MS) return;
    this.inertia = { vx, vy, start: now, last: now };
    this.queueFrame();
  }

  private queueFrame(): void {
    if (this.frameQueued) return;
    this.frameQueued = true;
    this.raf(() => this.frame());
  }

  private frame(): void {
    this.frameQueued = false;
    if (this.pending.x || this.pending.y) {
      const gain = Math.hypot(this.pending.x, this.pending.y) > FAST_STEP_PX ? FAST_GAIN : GAIN;
      this.send('pointer.move', this.pending.x * gain, this.pending.y * gain);
      this.pending = { x: 0, y: 0 };
    }
    const inertia = this.inertia;
    if (inertia) {
      const now = this.now();
      const left = 1 - (now - inertia.start) / INERTIA_MS;
      if (left <= 0) {
        this.inertia = null;
      } else {
        const dt = now - inertia.last;
        inertia.last = now;
        this.scroll.x += inertia.vx * dt * left;
        this.scroll.y += inertia.vy * dt * left;
      }
    }
    if (this.scroll.x || this.scroll.y) {
      this.send('pointer.scroll', this.scroll.x, this.scroll.y);
      this.scroll = { x: 0, y: 0 };
    }
    if (this.inertia) this.queueFrame();
  }

  /** Keeps the fractions so slow finger movement still adds up to whole pixels. */
  private send(action: 'pointer.move' | 'pointer.scroll', x: number, y: number): void {
    const fx = x + this.carry.x;
    const fy = y + this.carry.y;
    const dx = Math.round(fx);
    const dy = Math.round(fy);
    this.carry = { x: fx - dx, y: fy - dy };
    if (dx || dy) this.out(action, { dx: dx || 0, dy: dy || 0 });
  }
}
