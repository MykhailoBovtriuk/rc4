import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { buildManifest, checkRelease } from '../scripts/update-manifest.mjs';

const FILES = [
  'rc4-macos-arm64.app.tar.gz',
  'rc4-macos-x64.app.tar.gz',
  'rc4-windows-x64-setup.exe',
  'rc4-windows-x86-setup.exe',
  'rc4-windows-arm64-setup.exe',
];
let dir;
beforeEach(() => {
  dir = mkdtempSync(join(tmpdir(), 'rc4-manifest-'));
  for (const f of FILES) writeFileSync(join(dir, `${f}.sig`), `sig of ${f}\n`);
});
afterEach(() => rmSync(dir, { recursive: true }));

describe('update manifest', () => {
  it('lists every system with the signature text and the file of this very release', () => {
    const m = buildManifest(dir, 'v0.2.0-beta.1');
    expect(m.version).toBe('0.2.0-beta.1');
    expect(Object.keys(m.platforms).sort()).toEqual(['darwin-aarch64', 'darwin-x86_64', 'windows-aarch64', 'windows-i686', 'windows-x86_64']);
    expect(m.platforms['windows-i686']).toEqual({
      signature: 'sig of rc4-windows-x86-setup.exe',
      url: 'https://github.com/MykhailoBovtriuk/rc4/releases/download/v0.2.0-beta.1/rc4-windows-x86-setup.exe',
    });
  });
  it('stops when a signature is missing', () => {
    rmSync(join(dir, `${FILES[0]}.sig`));
    expect(() => buildManifest(dir, 'v0.2.0')).toThrow(FILES[0]);
  });
});

describe('release check', () => {
  const conf = { version: '0.2.0', plugins: { updater: { pubkey: 'key' } } };
  it('accepts a tag that matches the app', () => {
    expect(() => checkRelease(conf, 'v0.2.0')).not.toThrow();
  });
  it('refuses a forgotten version or a missing public key', () => {
    expect(() => checkRelease(conf, 'v0.2.1')).toThrow('0.2.0');
    expect(() => checkRelease({ ...conf, plugins: { updater: { pubkey: '' } } }, 'v0.2.0')).toThrow('pubkey');
  });
});
