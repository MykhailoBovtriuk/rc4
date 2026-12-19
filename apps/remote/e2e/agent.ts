import { type ChildProcess, spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { type Page, expect } from '@playwright/test';

const root = new URL('../../../', import.meta.url).pathname;
const binary = process.env.RC4_BIN ?? join(root, 'target/debug/rc4');
const remoteDir = join(root, 'apps/remote/dist');
const scratch = join(root, 'target/e2e');
const PORT = '47850';

export interface Agent {
  proc: ChildProcess;
  url: string;
  origin: string;
  /** Everything the agent printed so far. */
  output: () => string;
}

export function startAgent(dataDir: string, opts: { autoApprove?: boolean; language?: string } = {}): Promise<Agent> {
  const proc = spawn(
    binary,
    [
      'serve',
      '--fake',
      ...(opts.autoApprove === false ? [] : ['--auto-approve']),
      ...(opts.language ? ['--language', opts.language] : []),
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
        resolve({ proc, url: m[1]!, origin: new URL(m[1]!).origin, output: () => out });
      }
    });
    proc.on('exit', (code) => reject(new Error(`agent exited with ${code}:\n${out}`)));
  });
}

export function stopAgent(agent: Agent): Promise<void> {
  return new Promise((resolve) => {
    if (agent.proc.exitCode !== null) return resolve();
    agent.proc.once('exit', () => resolve());
    agent.proc.kill('SIGINT');
  });
}

export function freshDataDir(): string {
  return mkdtempSync(join(scratch, 'data-'));
}

export function resetScratch(): void {
  rmSync(scratch, { recursive: true, force: true });
  mkdirSync(scratch, { recursive: true });
}

/** Opens the QR link, taps Connect and waits for the «Connected» screen. */
export async function pair(page: Page, agent: Agent): Promise<void> {
  await page.goto(agent.url);
  await page.getByRole('button', { name: 'Connect' }).click();
  await expect(page.getByTestId('status')).toHaveText('Connected', { timeout: 10_000 });
}
