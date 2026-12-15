import { beforeEach, describe, expect, it } from 'vitest';
import { TrackpadGesture } from '../src/features/trackpad/trackpad.ts';

let clock = 0;
let frames: (() => void)[] = [];
let sent: [string, unknown][] = [];
let pad: TrackpadGesture;
const frame = () => frames.splice(0).forEach((f) => f());

beforeEach(() => {
  clock = 1000;
  frames = [];
  sent = [];
  pad = new TrackpadGesture(
    (action, args) => sent.push([action, args]),
    () => clock,
    (cb) => frames.push(cb),
  );
});

describe('TrackpadGesture', () => {
  it('a quick tap is a left click', () => {
    pad.down(1, 100, 100);
    clock += 100;
    pad.up(1, 102, 101);
    frame();
    expect(sent).toEqual([['pointer.click', { button: 'left', count: 1 }]]);
  });

  it('a slow tap is not a click', () => {
    pad.down(1, 100, 100);
    clock += 200;
    pad.up(1, 100, 100);
    frame();
    expect(sent).toEqual([]);
  });

  it('one finger moves the pointer once per frame with gain', () => {
    pad.down(1, 100, 100);
    pad.move(1, 104, 100);
    pad.move(1, 110, 100);
    expect(sent).toEqual([]);
    frame();
    expect(sent).toEqual([['pointer.move', { dx: 16, dy: 0 }]]);
  });

  it('a fast step gets more gain', () => {
    pad.down(1, 100, 100);
    pad.move(1, 120, 100);
    frame();
    expect(sent).toEqual([['pointer.move', { dx: 44, dy: 0 }]]);
  });

  it('two fingers moving up scroll the content down', () => {
    pad.down(1, 100, 200);
    pad.down(2, 150, 200);
    pad.move(1, 100, 180);
    pad.move(2, 150, 180);
    frame();
    expect(sent).toEqual([['pointer.scroll', { dx: 0, dy: 20 }]]);
  });

  it('a two-finger tap is a right click and never moves the pointer', () => {
    pad.down(1, 100, 100);
    pad.down(2, 140, 100);
    clock += 80;
    pad.up(1, 100, 100);
    pad.move(2, 143, 100);
    pad.up(2, 143, 100);
    frame();
    expect(sent).toEqual([['pointer.click', { button: 'right', count: 1 }]]);
  });

  it('a two-finger flick keeps scrolling for at most 300 ms, and a touch stops it', () => {
    pad.down(1, 100, 300);
    pad.down(2, 150, 300);
    for (let i = 0; i < 3; i++) {
      clock += 16;
      pad.move(1, 100, 300 - 20 * (i + 1));
      pad.move(2, 150, 300 - 20 * (i + 1));
      frame();
    }
    sent = [];
    pad.up(1, 100, 240);
    pad.up(2, 150, 240);
    clock += 16;
    frame();
    expect(sent.length).toBe(1);
    expect(sent[0]![0]).toBe('pointer.scroll');
    expect((sent[0]![1] as { dy: number }).dy).toBeGreaterThan(0);
    for (let i = 0; i < 30; i++) {
      clock += 16;
      frame();
    }
    const afterFlick = sent.length;
    clock += 16;
    frame();
    expect(sent.length).toBe(afterFlick);
    expect(frames).toEqual([]);

    pad.down(1, 100, 300);
    pad.down(2, 150, 300);
    for (let i = 0; i < 3; i++) {
      clock += 16;
      pad.move(1, 100, 300 - 20 * (i + 1));
      pad.move(2, 150, 300 - 20 * (i + 1));
      frame();
    }
    pad.up(1, 100, 240);
    pad.up(2, 150, 240);
    clock += 16;
    frame();
    sent = [];
    pad.down(3, 10, 10);
    clock += 16;
    frame();
    expect(sent).toEqual([]);
  });
});
