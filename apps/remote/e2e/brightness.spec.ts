import { expect, test } from '@playwright/test';
import { type Agent, freshDataDir, pair, resetScratch, startAgent, stopAgent } from './agent.ts';

test.beforeAll(resetScratch);

let agent: Agent;
test.beforeEach(async () => {
  agent = await startAgent(freshDataDir());
});
test.afterEach(async () => {
  await stopAgent(agent);
});

test('Control sets the brightness of the built-in screen', async ({ page }) => {
  await pair(page, agent);
  await page.getByRole('button', { name: 'Open remote' }).click();
  await page.getByRole('navigation').getByRole('button', { name: 'Control' }).click();
  await expect(page.getByTestId('brightness-text')).toHaveText('70%');
  await page.getByRole('button', { name: 'Brighter' }).click();
  await expect(page.getByTestId('brightness-text')).toHaveText('80%');
  await page.getByRole('button', { name: 'Dimmer' }).click();
  await page.getByRole('button', { name: 'Dimmer' }).click();
  await expect(page.getByTestId('brightness-text')).toHaveText('60%');
  await page.getByRole('slider', { name: 'Brightness' }).fill('25');
  await expect(page.getByTestId('brightness-text')).toHaveText('25%');
});
