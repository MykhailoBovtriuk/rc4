import { beforeEach, describe, expect, it } from 'vitest';
import { STRIP_GAIN, ScrollStrip } from '../src/features/trackpad/scrollStrip.ts';

let frames: (() => void)[] = [];
let sent: [string, unknown][] = [];
let strip: ScrollStrip;
const frame = () => frames.splice(0).forEach((f) => f());

beforeEach(() => {
  frames = [];
  sent = [];
  strip = new ScrollStrip(
    (action, args) => sent.push([action, args]),
    (cb) => frames.push(cb),
  );
});

describe('ScrollStrip', () => {
  it('a finger moving down scrolls like dragging a scrollbar down, once per frame', () => {
    strip.down(1, 100);
    strip.move(1, 104);
    strip.move(1, 110);
    expect(sent).toEqual([]);
    frame();
    expect(sent).toEqual([['pointer.scroll', { dx: 0, dy: 10 * STRIP_GAIN }]]);
  });

  it('a finger moving up scrolls back', () => {
    strip.down(1, 100);
    strip.move(1, 90);
    frame();
    expect(sent).toEqual([['pointer.scroll', { dx: 0, dy: -10 * STRIP_GAIN }]]);
  });

  it('keeps the fractions of slow movement', () => {
    const tiny = 0.4 / STRIP_GAIN;
    strip.down(1, 100);
    strip.move(1, 100 + tiny);
    frame();
    strip.move(1, 100 + 2 * tiny);
    frame();
    expect(sent).toEqual([['pointer.scroll', { dx: 0, dy: 1 }]]);
  });

  it('follows only the finger that touched it, and stops when it lifts', () => {
    strip.down(1, 100);
    strip.move(2, 150);
    strip.up(1, 100);
    strip.move(1, 120);
    frame();
    expect(sent).toEqual([]);
  });
});
