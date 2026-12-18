#!/usr/bin/env node
// Usage: node update-manifest.mjs check <tag>          before building: the tag, version and key fit
//        node update-manifest.mjs build <tag> <dir>    prints latest.json from the .sig files in <dir>
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const DOWNLOADS = 'https://github.com/MykhailoBovtriuk/rc4/releases/download';
const CONFIG = new URL('../src-tauri/tauri.conf.json', import.meta.url);
const FILES = {
  'darwin-aarch64': 'rc4-macos-arm64.app.tar.gz',
  'darwin-x86_64': 'rc4-macos-x64.app.tar.gz',
  'windows-x86_64': 'rc4-windows-x64-setup.exe',
  'windows-i686': 'rc4-windows-x86-setup.exe',
  'windows-aarch64': 'rc4-windows-arm64-setup.exe',
};

export function buildManifest(dir, tag) {
  const platforms = {};
  for (const [system, file] of Object.entries(FILES)) {
    const sig = join(dir, `${file}.sig`);
    if (!existsSync(sig)) throw new Error(`no signature for ${file}`);
    platforms[system] = { signature: readFileSync(sig, 'utf8').trim(), url: `${DOWNLOADS}/${tag}/${file}` };
  }
  return { version: tag.replace(/^v/, ''), platforms };
}

export function checkRelease(conf, tag) {
  if (`v${conf.version}` !== tag) throw new Error(`the tag is ${tag}, but tauri.conf.json says ${conf.version}`);
  if (!conf.plugins.updater.pubkey) throw new Error('plugins.updater.pubkey in tauri.conf.json is empty: updates could not be verified');
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [command, tag, dir] = process.argv.slice(2);
  if (command === 'check') checkRelease(JSON.parse(readFileSync(CONFIG, 'utf8')), tag);
  else console.log(JSON.stringify(buildManifest(dir, tag), null, 2));
}
