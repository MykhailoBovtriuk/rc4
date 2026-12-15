#!/usr/bin/env node
// Usage: node tools/check-structure.mjs
// Checks what clippy, cargo and oxlint cannot: Rust file size, which crates may depend on which,
// and that the remote UI's features, shared and lib folders only import downwards.
import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';

const MAX_CODE_LINES = 300;
const RUST_SOURCE_DIRS = ['crates', 'apps/desktop/src-tauri/src'];

// Internal crates each crate may use; anything else from the workspace is a layering error.
const ALLOWED_INTERNAL = {
  'rc4-proto': [],
  'rc4-crypto': ['rc4-proto'],
  'rc4-platform': ['rc4-proto'],
  'rc4-platform-macos': ['rc4-platform', 'rc4-proto'],
  'rc4-platform-windows': ['rc4-platform', 'rc4-proto'],
  'rc4-core': ['rc4-crypto', 'rc4-platform', 'rc4-proto'],
  'rc4-server': ['rc4-core', 'rc4-crypto', 'rc4-platform', 'rc4-proto'],
  'rc4-agent': ['rc4-core', 'rc4-crypto', 'rc4-platform', 'rc4-proto', 'rc4-server'],
  'rc4-cli': [
    'rc4-agent',
    'rc4-core',
    'rc4-crypto',
    'rc4-platform',
    'rc4-platform-macos',
    'rc4-platform-windows',
    'rc4-proto',
    'rc4-server',
  ],
  'rc4-desktop': [
    'rc4-agent',
    'rc4-core',
    'rc4-platform',
    'rc4-platform-macos',
    'rc4-platform-windows',
    'rc4-proto',
    'rc4-server',
  ],
};

// The core and the OS adapters stay free of network and UI code.
const FORBIDDEN_EXTERNAL = {
  'rc4-proto': ['axum', 'tokio', 'tauri'],
  'rc4-crypto': ['axum', 'tokio', 'tauri'],
  'rc4-platform': ['axum', 'tauri', 'mdns-sd', 'if-addrs'],
  'rc4-platform-macos': ['axum', 'tauri', 'mdns-sd', 'if-addrs'],
  'rc4-platform-windows': ['axum', 'tauri', 'mdns-sd', 'if-addrs'],
  'rc4-core': ['axum', 'tauri', 'mdns-sd', 'if-addrs', 'objc2', 'objc2-app-kit'],
};

const errors = [];

function* rustFiles(dir) {
  for (const name of readdirSync(dir)) {
    if (name === 'target' || name === 'tests' || name === 'examples' || name === 'benches') continue;
    const p = join(dir, name);
    if (statSync(p).isDirectory()) yield* rustFiles(p);
    else if (name.endsWith('.rs')) yield p;
  }
}

function codeLines(text) {
  let count = 0;
  let inBlockComment = false;
  for (const raw of text.split('\n')) {
    const line = raw.trim();
    if (line === '#[cfg(test)]') break;
    if (inBlockComment) {
      if (line.includes('*/')) inBlockComment = false;
      continue;
    }
    if (line.startsWith('/*')) {
      inBlockComment = !line.includes('*/');
      continue;
    }
    if (line === '' || line.startsWith('//')) continue;
    count++;
  }
  return count;
}

for (const dir of RUST_SOURCE_DIRS) {
  for (const file of rustFiles(dir)) {
    if (!file.includes('/src/') && !file.startsWith('apps/')) continue;
    const n = codeLines(readFileSync(file, 'utf8'));
    if (n > MAX_CODE_LINES) {
      errors.push(`${relative('.', file)}: ${n} lines of code, limit ${MAX_CODE_LINES} (tests excluded)`);
    }
  }
}

const meta = JSON.parse(
  execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps'], { encoding: 'utf8' }),
);
const workspace = new Set(meta.packages.map((p) => p.name));
for (const pkg of meta.packages) {
  const allowed = ALLOWED_INTERNAL[pkg.name];
  if (!allowed) {
    errors.push(`${pkg.name}: not listed in tools/check-structure.mjs; add its allowed dependencies`);
    continue;
  }
  const forbidden = FORBIDDEN_EXTERNAL[pkg.name] ?? [];
  for (const dep of pkg.dependencies) {
    if (dep.kind === 'dev') continue;
    if (workspace.has(dep.name) && !allowed.includes(dep.name)) {
      errors.push(`${pkg.name} must not depend on ${dep.name}`);
    }
    if (forbidden.includes(dep.name)) {
      errors.push(`${pkg.name} must not depend on ${dep.name}`);
    }
  }
}

const UI_SRC = 'apps/remote/src';

function* tsFiles(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) yield* tsFiles(p);
    else if (/\.tsx?$/.test(name)) yield p;
  }
}

/** 'features/<name>', 'shared', 'lib' or null for the app root. */
function uiArea(file) {
  const [top, name] = relative(UI_SRC, file).split('/');
  if (top === 'features') return `features/${name}`;
  return top === 'shared' || top === 'lib' ? top : null;
}

for (const file of tsFiles(UI_SRC)) {
  const from = uiArea(file);
  if (!from) continue;
  for (const [, spec] of readFileSync(file, 'utf8').matchAll(/from '(\.[^']+)'/g)) {
    const to = uiArea(resolve(dirname(file), spec));
    const upward =
      (from === 'lib' && to !== 'lib' && to !== null) ||
      (from === 'shared' && to?.startsWith('features/')) ||
      (from.startsWith('features/') && to?.startsWith('features/') && to !== from);
    if (upward) errors.push(`${relative('.', file)}: ${from} must not import ${to} ('${spec}')`);
  }
}

if (errors.length > 0) {
  for (const e of errors) console.error(e);
  process.exit(1);
}
console.log('structure ok');
