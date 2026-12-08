#!/usr/bin/env node
// Usage: node tools/check-bundle-size.mjs <dist dir> <max gzip bytes>
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const [dir, maxArg] = process.argv.slice(2);
if (!dir || !maxArg) {
  console.error('usage: check-bundle-size.mjs <dist dir> <max gzip bytes>');
  process.exit(2);
}
const max = Number(maxArg);

function* jsFiles(d) {
  for (const name of readdirSync(d)) {
    const p = join(d, name);
    if (statSync(p).isDirectory()) yield* jsFiles(p);
    else if (/\.(m?js)$/.test(name)) yield p;
  }
}

let total = 0;
for (const f of jsFiles(dir)) {
  const size = gzipSync(readFileSync(f), { level: 9 }).length;
  total += size;
  console.log(`${size.toString().padStart(8)}  ${f}`);
}
console.log(`${total.toString().padStart(8)}  total gzip bytes (limit ${max})`);
if (total === 0) {
  console.error('no JS files found; was the remote built?');
  process.exit(1);
}
if (total > max) {
  console.error(`bundle is ${total - max} bytes over the limit`);
  process.exit(1);
}
