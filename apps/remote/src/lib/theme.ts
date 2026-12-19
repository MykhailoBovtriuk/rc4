import type { Theme } from '@rc4/proto-ts';

/** The browser paints its own bars in the page background, `--bg` of `styles.css`. */
const BAR: Record<Theme, string> = { dark: '#0D0E11', light: '#F4F5F7' };

export function applyTheme(theme: Theme, doc: Document = document): void {
  doc.documentElement.dataset.theme = theme;
  doc.querySelector('meta[name="theme-color"]')?.setAttribute('content', BAR[theme]);
  doc.querySelector('meta[name="color-scheme"]')?.setAttribute('content', theme);
}
