import { describe, expect, it } from 'vitest';
import { type Box, layoutReport } from '../src/lib/layoutProbe.ts';

const view = { innerWidth: 402, clientWidth: 402, scrollWidth: 402, visualWidth: 402, scale: 1 };

describe('layoutReport', () => {
  it('says the layout fits when nothing sticks out', () => {
    const boxes: Box[] = [{ name: 'div.main', left: 0, right: 402 }];
    expect(layoutReport(view, boxes)).toBe('layout fits: inner 402, client 402, scroll 402, visual 402 at 1x');
  });

  it('names the widest boxes that stick out past the right edge', () => {
    const boxes: Box[] = [
      { name: 'div.pad', left: 12, right: 430 },
      { name: 'nav.nav', left: 0, right: 402 },
      { name: 'span.label', left: 300, right: 460 },
    ];
    expect(layoutReport({ ...view, scrollWidth: 460, scale: 1.2 }, boxes)).toBe(
      'layout too wide: inner 402, client 402, scroll 460, visual 402 at 1.2x; past the edge: span.label 300..460, div.pad 12..430',
    );
  });
});
