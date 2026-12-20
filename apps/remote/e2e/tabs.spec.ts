import { type APIRequestContext, expect, test } from '@playwright/test';
import { type Agent, freshDataDir, pair, resetScratch, startAgent, stopAgent } from './agent.ts';

test.beforeAll(resetScratch);

let agent: Agent;
test.beforeEach(async () => {
  agent = await startAgent(freshDataDir());
});
test.afterEach(async () => {
  await stopAgent(agent);
});

async function lastExecuted(request: APIRequestContext): Promise<string | undefined> {
  const names = (await (await request.get(`${agent.origin}/debug/executed`)).json()) as string[];
  return names[names.length - 1];
}

test('every tab drives the computer', async ({ page, request }) => {
  await pair(page, agent);
  await page.getByRole('button', { name: 'Open remote' }).click();
  const nav = page.getByRole('navigation');

  await expect(page.getByTestId('title')).toHaveText('Spotify');
  await expect(page.getByText('Demo track')).toBeVisible();
  await page.getByRole('button', { name: 'Pause' }).click();
  await expect.poll(() => lastExecuted(request)).toBe('media.playPause');

  await nav.getByRole('button', { name: 'Apps' }).click();
  await page.getByRole('button', { name: 'Safari' }).click();
  await expect(page.getByTestId('title')).toHaveText('Safari');
  await page.getByRole('button', { name: 'New tab' }).click();
  await expect.poll(() => lastExecuted(request)).toBe('browser.tabNew');
  await page.getByRole('button', { name: 'Quit app' }).click();
  await page.getByRole('alertdialog').getByRole('button', { name: 'Quit app' }).click();
  await expect.poll(() => lastExecuted(request)).toBe('app.quit');

  await nav.getByRole('button', { name: 'Apps' }).click();
  const safari = (await page.getByRole('button', { name: 'Safari', exact: true }).boundingBox())!;
  await page.mouse.move(safari.x + 20, safari.y + 20);
  await page.mouse.down();
  await page.waitForTimeout(700);
  await page.mouse.up();
  await expect(page.getByRole('alertdialog')).toHaveAccessibleName('Quit Safari?');
  await page.getByRole('alertdialog').getByRole('button', { name: 'Cancel' }).click();

  await nav.getByRole('button', { name: 'Trackpad' }).click();
  await page.getByRole('button', { name: /Double/ }).click();
  await expect.poll(() => lastExecuted(request)).toBe('pointer.click');
  const pad = page.getByTestId('trackpad');
  const box = (await pad.boundingBox())!;
  await page.mouse.move(box.x + 50, box.y + 50);
  await page.mouse.down();
  await page.mouse.move(box.x + 120, box.y + 90, { steps: 8 });
  await page.mouse.up();
  await expect.poll(() => lastExecuted(request)).toBe('pointer.move');
  const strip = (await page.getByTestId('trackpad-scroll').boundingBox())!;
  await page.mouse.move(strip.x + strip.width / 2, strip.y + 60);
  await page.mouse.down();
  await page.mouse.move(strip.x + strip.width / 2, strip.y + 140, { steps: 8 });
  await page.mouse.up();
  await expect.poll(() => lastExecuted(request)).toBe('pointer.scroll');

  await nav.getByRole('button', { name: 'Desktops' }).click();
  await expect(page.getByTestId('desktop-of')).toHaveText('Desktop 1 of 3');
  const zone = (await page.getByTestId('desktops').boundingBox())!;
  await page.mouse.move(zone.x + 300, zone.y + 400);
  await page.mouse.down();
  await page.mouse.move(zone.x + 100, zone.y + 405, { steps: 4 });
  await page.mouse.up();
  await expect.poll(() => lastExecuted(request)).toBe('desktop.next');

  await nav.getByRole('button', { name: 'Control' }).click();
  await page.getByRole('button', { name: /Screen off/ }).click();
  await expect.poll(() => lastExecuted(request)).toBe('power.screenOff');
  await expect(page.getByTestId('toast')).toHaveText('Screen off, the computer stays online');
  await expect(page.getByTestId('screen-off')).toHaveText('The computer screen is off. Turn it on to control it.');
  await expect(nav.getByRole('button', { name: 'Trackpad' })).toBeDisabled();
  await expect(page.getByRole('button', { name: /Lock/ })).toHaveCSS('pointer-events', 'none');
  await page.getByRole('button', { name: /Wake screen/ }).click();
  await expect.poll(() => lastExecuted(request)).toBe('power.wake');
  await expect(page.getByTestId('screen-off')).toHaveCount(0);
  await expect(nav.getByRole('button', { name: 'Trackpad' })).toBeEnabled();

  await page.getByRole('button', { name: /Disconnect from/ }).click();
  await page.getByRole('alertdialog').getByRole('button', { name: 'Disconnect' }).click();
  await expect(page.getByTestId('status')).toHaveText('Scan the QR code on the computer');
  await page.reload();
  await expect(page.getByTestId('status')).toHaveText('Scan the QR code on the computer');
});

test('a computer that drops off locks the remote on Control', async ({ page }) => {
  await pair(page, agent);
  await page.getByRole('button', { name: 'Open remote' }).click();
  const nav = page.getByRole('navigation');
  await nav.getByRole('button', { name: 'Trackpad' }).click();
  await stopAgent(agent);
  await expect(nav.getByRole('button', { name: 'Apps' })).toBeDisabled();
  await expect(page.getByTestId('title')).toHaveText('Control', { timeout: 6000 });
  await expect(page.getByRole('button', { name: /Disconnect from/ })).toBeEnabled();
});

/** True when nothing on the page can scroll and nothing is cut off at the bottom of a tab. */
function fits(): boolean {
  const doc = document.scrollingElement!;
  if (doc.scrollHeight > doc.clientHeight || doc.scrollWidth > doc.clientWidth) return false;
  const main = document.querySelector<HTMLElement>('.main')!;
  return main.scrollHeight <= main.clientHeight + 1;
}

test('no tab scrolls, even on a short screen in Safari', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 460 });
  await pair(page, agent);
  await page.getByRole('button', { name: 'Open remote' }).click();
  const nav = page.getByRole('navigation');
  for (const app of ['Spotify', 'Safari', 'Notes']) {
    await nav.getByRole('button', { name: 'Apps' }).click();
    await page.getByRole('button', { name: app, exact: true }).click();
    await expect(page.getByTestId('title')).toHaveText(app);
    expect(await page.evaluate(fits), app).toBe(true);
  }
  for (const tab of ['Apps', 'Trackpad', 'Desktops', 'Control']) {
    await nav.getByRole('button', { name: tab }).click();
    expect(await page.evaluate(fits), tab).toBe(true);
  }
});

test('apps that do not fit scroll inside their list, and the tabs stay put', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 400 });
  await pair(page, agent);
  await page.getByRole('button', { name: 'Open remote' }).click();
  const nav = page.getByRole('navigation');
  await nav.getByRole('button', { name: 'Apps' }).click();
  const navBefore = (await nav.boundingBox())!;
  const list = page.getByTestId('apps-grid');
  await expect(page.getByRole('button', { name: 'Notes', exact: true })).not.toBeInViewport({ ratio: 0.99 });
  const box = (await list.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + 20);
  await page.mouse.wheel(0, 400);
  await expect.poll(() => list.evaluate((el) => el.scrollTop)).toBeGreaterThan(0);
  await expect(page.getByRole('button', { name: 'Notes', exact: true })).toBeInViewport({ ratio: 0.99 });
  expect(await nav.boundingBox()).toEqual(navBefore);
  expect(await page.evaluate(fits)).toBe(true);
});
