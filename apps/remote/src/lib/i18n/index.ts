import type { Language } from '@rc4/proto-ts';
import { type Key, en } from './en.ts';
import { nl } from './nl.ts';
import { uk } from './uk.ts';

export type { Key };

const TABLES: Record<Language, Record<Key, string>> = { uk, nl, en };
const listeners = new Set<() => void>();

const known = (tag: string): Language => (tag in TABLES ? (tag as Language) : 'en');

// The computer puts its language into the page, so even the first screen is right.
let current: Language = known(typeof document === 'undefined' ? 'en' : document.documentElement.lang);

export function locale(): Language {
  return current;
}

export function setLocale(tag: string): void {
  const next = known(tag);
  if (next === current) return;
  current = next;
  if (typeof document !== 'undefined') document.documentElement.lang = next;
  for (const cb of listeners) cb();
}

export function onLocale(cb: () => void): () => void {
  listeners.add(cb);
  return () => listeners.delete(cb);
}

export function format(table: Record<Key, string>, key: Key, vars?: Record<string, string | number>): string {
  const text = table[key];
  return vars ? text.replace(/\{(\w+)\}/g, (m, name: string) => (name in vars ? String(vars[name]) : m)) : text;
}

export function t(key: Key, vars?: Record<string, string | number>): string {
  return format(TABLES[current], key, vars);
}
