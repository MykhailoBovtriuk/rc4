#!/usr/bin/env node
// Usage: pnpm dev [-- <tauri dev args>], e.g. pnpm dev -- --features fake
//
// One command for development: rebuilds the phone remote (apps/remote/dist) on every save and runs the desktop app
// with `tauri dev`. A debug build of rc4-server reads apps/remote/dist from disk on each request (rust-embed embeds
// files only in release builds), so reloading the page on the phone shows the change without restarting the app.
import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';

const wanted = Number(readFileSync(new URL('../.nvmrc', import.meta.url), 'utf8').trim());
const major = Number(process.versions.node.split('.')[0]);
if (major < wanted) {
  console.error(`rc4 needs Node ${wanted}, this is ${process.versions.node}. Run \`nvm use\` and try again.`);
  process.exit(1);
}

const windows = process.platform === 'win32';
const children = [];
let stopping = false;

function run(name, args) {
  // On Unix each child leads its own process group, so stopping it also stops what pnpm started under it.
  const child = spawn('pnpm', args, { stdio: 'inherit', detached: !windows, shell: windows });
  child.on('exit', (code, signal) => {
    if (!stopping) {
      console.error(`\n[dev] ${name} stopped (${signal ?? `code ${code}`}), stopping the rest`);
      stop(code ?? 1);
    }
  });
  children.push(child);
}

function stop(code) {
  stopping = true;
  for (const child of children) {
    try {
      if (windows) child.kill();
      else process.kill(-child.pid, 'SIGTERM');
    } catch {
      // Already gone.
    }
  }
  process.exitCode = code;
}

process.on('SIGINT', () => stop(0));
process.on('SIGTERM', () => stop(0));

run('remote watch', ['--filter', '@rc4/remote', 'exec', 'vite', 'build', '--watch']);
run('tauri dev', ['--filter', '@rc4/desktop', 'tauri', 'dev', ...process.argv.slice(2)]);
