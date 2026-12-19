import { expect, test } from '@playwright/test';
import { freshDataDir, resetScratch, startAgent, stopAgent } from './agent.ts';

test.beforeAll(resetScratch);

/** Taps Connect and reports the keypad of the field focused before the tap handler returns. */
function tapConnect(): string | null {
  document.addEventListener('focusout', (e) => {
    if (!e.relatedTarget) document.documentElement.dataset.keyboardLost = 'yes';
  });
  const button = [...document.querySelectorAll('button')].find((b) => b.textContent === 'Connect');
  button!.click();
  const el = document.activeElement;
  return el instanceof HTMLInputElement ? el.inputMode : null;
}

// iOS Safari opens the keyboard only for a focus made inside the tap, and keeps it while focus moves between fields.
test('the tap on Connect opens the number pad and keeps it for the code', async ({ page }) => {
  const agent = await startAgent(freshDataDir(), { autoApprove: false });
  try {
    await page.goto(agent.url);
    await expect(page.getByRole('button', { name: 'Connect' })).toBeVisible();
    expect(await page.evaluate(tapConnect)).toBe('numeric');
    const box = page.getByLabel('Code from the computer');
    await expect(box).toBeFocused({ timeout: 10_000 });
    await expect(box).toHaveAttribute('inputmode', 'numeric');
    await expect(box).toHaveAttribute('autocomplete', 'one-time-code');
    expect(await page.evaluate(() => document.documentElement.dataset.keyboardLost)).toBeUndefined();
  } finally {
    await stopAgent(agent);
  }
});

test('the number pad closes when no code is needed', async ({ page }) => {
  const agent = await startAgent(freshDataDir());
  try {
    await page.goto(agent.url);
    await page.getByRole('button', { name: 'Connect' }).click();
    await expect(page.getByTestId('status')).toHaveText('Connected', { timeout: 10_000 });
    expect(await page.evaluate(() => document.activeElement?.tagName)).toBe('BODY');
  } finally {
    await stopAgent(agent);
  }
});
