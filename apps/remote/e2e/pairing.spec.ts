import { type ChildProcess, spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';

const root = new URL('../../../', import.meta.url).pathname;
const binary = process.env.RC4_BIN ?? join(root, 'target/debug/rc4');
const remoteDir = join(root, 'apps/remote/dist');
const scratch = join(root, 'target/e2e');
const PORT = '47850';

interface Agent {
  proc: ChildProcess;
  url: string;
  origin: string;
}

function startAgent(dataDir: string): Promise<Agent> {
  const proc = spawn(
    binary,
    [
      'serve',
      '--fake',
      '--auto-approve',
      '--data-dir',
      dataDir,
      '--remote-dir',
      remoteDir,
      '--port',
      PORT,
      '--bind',
      '127.0.0.1',
    ],
    { stdio: ['ignore', 'pipe', 'inherit'] },
  );
  return new Promise((resolve, reject) => {
    let out = '';
    const timer = setTimeout(() => reject(new Error(`agent printed no RC4_URL:\n${out}`)), 15_000);
    proc.stdout!.on('data', (chunk: Buffer) => {
      out += chunk.toString();
      const m = /^RC4_URL (\S+)$/m.exec(out);
      if (m) {
        clearTimeout(timer);
        resolve({ proc, url: m[1]!, origin: new URL(m[1]!).origin });
      }
    });
    proc.on('exit', (code) => reject(new Error(`agent exited with ${code}:\n${out}`)));
  });
}

function stopAgent(agent: Agent): Promise<void> {
  return new Promise((resolve) => {
    if (agent.proc.exitCode !== null) return resolve();
    agent.proc.once('exit', () => resolve());
    agent.proc.kill('SIGINT');
  });
}

function freshDataDir(): string {
  return mkdtempSync(join(scratch, 'data-'));
}

test.beforeAll(() => {
  rmSync(scratch, { recursive: true, force: true });
  mkdirSync(scratch, { recursive: true });
});

test('pair with the QR, send a command, reconnect, fall back to the QR after a key change', async ({
  page,
  request,
}) => {
  const dataDir = freshDataDir();
  let agent = await startAgent(dataDir);
  try {
    await page.goto(agent.url);
    await expect(page.getByTestId('status')).toHaveText('Connected', { timeout: 10_000 });
    expect(new URL(page.url()).hash).toBe('');

    await page.getByRole('button', { name: 'Louder' }).click();
    await expect
      .poll(async () => (await request.get(`${agent.origin}/debug/executed`)).json())
      .toContain('volume.step');

    await page.reload();
    await expect(page.getByTestId('status')).toHaveText('Connected', { timeout: 10_000 });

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
    await page.goto(agent.url);
    await expect(page.getByTestId('status')).toHaveText('Connected', { timeout: 10_000 });

    const other = await browser.newContext({ viewport: { width: 390, height: 844 } });
    const second = await other.newPage();
    await second.goto(agent.url);
    await expect(second.getByTestId('status')).toHaveText('The code has expired, scan a new QR', {
      timeout: 10_000,
    });
    await other.close();
  } finally {
    await stopAgent(agent);
  }
});
