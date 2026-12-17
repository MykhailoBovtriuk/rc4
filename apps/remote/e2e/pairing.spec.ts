import { expect, test } from '@playwright/test';
import { freshDataDir, pair, resetScratch, startAgent, stopAgent } from './agent.ts';
import { rmSync } from 'node:fs';

test.beforeAll(resetScratch);

test('pair with the QR, send a command, reconnect, fall back to the QR after a key change', async ({
  page,
  request,
}) => {
  const dataDir = freshDataDir();
  let agent = await startAgent(dataDir);
  try {
    await page.goto(agent.url);
    await expect(page.getByRole('heading', { name: 'Connect to the computer' })).toBeVisible();
    expect(new URL(page.url()).hash).toBe('');
    await page.getByRole('button', { name: 'Connect' }).click();
    await expect(page.getByTestId('status')).toHaveText('Connected', { timeout: 10_000 });
    await page.getByRole('button', { name: 'Open remote' }).click();

    await page.getByRole('button', { name: 'Louder' }).click();
    await expect
      .poll(async () => (await request.get(`${agent.origin}/debug/executed`)).json())
      .toContain('volume.step');

    await page.reload();
    await expect(page.getByTestId('title')).toHaveText('Spotify', { timeout: 10_000 });

    await stopAgent(agent);
    rmSync(dataDir, { recursive: true, force: true });
    agent = await startAgent(dataDir);
    await expect(page.getByTestId('status')).toHaveText('Scan the QR code on the computer', {
      timeout: 15_000,
    });
  } finally {
    await stopAgent(agent);
  }
});

test('an already used QR shows that the code has expired', async ({ page, browser }) => {
  const agent = await startAgent(freshDataDir());
  try {
    await pair(page, agent);

    const other = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const second = await other.newPage();
    await second.goto(agent.url);
    await second.getByRole('button', { name: 'Connect' }).click();
    await expect(second.getByTestId('status')).toHaveText('The code has expired, scan a new QR', {
      timeout: 10_000,
    });
    await other.close();
  } finally {
    await stopAgent(agent);
  }
});

test('the phone connects after typing the code shown on the computer', async ({ page }) => {
  const agent = await startAgent(freshDataDir(), { autoApprove: false });
  try {
    await page.goto(agent.url);
    await page.getByRole('button', { name: 'Connect' }).click();
    await expect(page.getByRole('heading', { name: 'Type the code from the computer' })).toBeVisible({
      timeout: 10_000,
    });
    let code = '';
    await expect
      .poll(() => {
        code = /Type this code on the phone: (\d{4})/.exec(agent.output())?.[1] ?? '';
        return code;
      })
      .toMatch(/^\d{4}$/);
    const wrong = code === '0000' ? '1111' : '0000';
    const box = page.getByLabel('Code from the computer');
    await box.fill(wrong);
    await expect(page.getByRole('alert')).toBeVisible();
    await box.fill(code);
    await expect(page.getByTestId('status')).toHaveText('Connected', { timeout: 10_000 });
    expect(agent.output()).toContain('connected.');
  } finally {
    await stopAgent(agent);
  }
});

test.describe('a phone set to Ukrainian', () => {
  test.use({ locale: 'uk-UA' });

  test('still shows the language chosen on the computer', async ({ page }) => {
    const agent = await startAgent(freshDataDir(), { language: 'nl' });
    try {
      await page.goto(agent.url);
      await expect(page.getByRole('heading', { name: 'Verbinden met de computer' })).toBeVisible();
      await page.getByRole('button', { name: 'Verbind' }).click();
      await expect(page.getByTestId('status')).toHaveText('Verbonden', { timeout: 10_000 });
      await page.getByRole('button', { name: 'Open afstandsbediening' }).click();
      await expect(page.getByRole('navigation').getByRole('button', { name: 'Bureaubladen' })).toBeVisible();
      expect(await page.locator('html').getAttribute('lang')).toBe('nl');
    } finally {
      await stopAgent(agent);
    }
  });
});
