import { expect, test } from '@playwright/test';
import { freshDataDir, pair, resetScratch, startAgent, stopAgent } from './agent.ts';

test.beforeAll(resetScratch);

test('Hide logs, left of Export CSV, closes the log panel', async ({ page }) => {
  const agent = await startAgent(freshDataDir());
  try {
    await pair(page, agent);
    await page.getByRole('button', { name: 'Open remote' }).click();
    await page.getByRole('navigation').getByRole('button', { name: 'Control' }).click();
    await page.getByRole('button', { name: 'Show logs' }).click();

    const logs = page.getByTestId('logs');
    const hide = logs.getByRole('button', { name: 'Hide logs' });
    await expect(hide).toBeVisible({ timeout: 5_000 });
    const hideBox = (await hide.boundingBox())!;
    const exportBox = (await logs.getByRole('button', { name: 'Export CSV' }).boundingBox())!;
    expect(hideBox.x + hideBox.width).toBeLessThan(exportBox.x);
    await logs.screenshot({ path: test.info().outputPath('logs.png') });

    await hide.click();
    await expect(logs).toBeHidden();
    await expect(page.getByRole('button', { name: 'Show logs' })).toBeVisible();
  } finally {
    await stopAgent(agent);
  }
});
