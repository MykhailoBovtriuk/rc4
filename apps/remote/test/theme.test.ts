import { readFileSync } from 'node:fs';
import { describe, expect, it, vi } from 'vitest';
import { applyTheme } from '../src/lib/theme.ts';

const css = readFileSync(new URL('../src/shared/ui/styles.css', import.meta.url), 'utf8');

describe('theme', () => {
  it('marks the page and colours the browser bars', () => {
    const metas: Record<string, string> = {};
    const doc = {
      documentElement: { dataset: {} as Record<string, string> },
      querySelector: (selector: string) => ({
        setAttribute: vi.fn((_: string, value: string) => {
          metas[selector] = value;
        }),
      }),
    };
    applyTheme('light', doc as unknown as Document);
    expect(doc.documentElement.dataset.theme).toBe('light');
    expect(metas).toEqual({ 'meta[name="theme-color"]': '#F4F5F7', 'meta[name="color-scheme"]': 'light' });
    applyTheme('dark', doc as unknown as Document);
    expect(metas['meta[name="theme-color"]']).toBe('#0D0E11');
  });

  it('gives the light theme every colour the dark one has', () => {
    const tokens = (block: string) => [...block.matchAll(/(--[\w-]+):/g)].map((m) => m[1]).toSorted();
    const block = (selector: string) => css.slice(css.indexOf(selector)).split('}')[0]!;
    expect(tokens(block(":root[data-theme='light']"))).toEqual(tokens(block(':root {')));
  });
});
