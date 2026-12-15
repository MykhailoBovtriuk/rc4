import { type Key, en } from './en.ts';
import { uk } from './uk.ts';

export type Locale = 'en' | 'uk';
export type { Key };

export function pickLocale(langs: readonly string[]): Locale {
  return langs.some((l) => l.toLowerCase().split('-')[0] === 'uk') ? 'uk' : 'en';
}

export function format(table: Record<Key, string>, key: Key, vars?: Record<string, string | number>): string {
  const text = table[key];
  return vars ? text.replace(/\{(\w+)\}/g, (m, name: string) => (name in vars ? String(vars[name]) : m)) : text;
}

const table: Record<Key, string> =
  typeof navigator !== 'undefined' && pickLocale(navigator.languages ?? [navigator.language]) === 'uk' ? uk : en;

if (typeof document !== 'undefined') document.documentElement.lang = table === uk ? 'uk' : 'en';

export function t(key: Key, vars?: Record<string, string | number>): string {
  return format(table, key, vars);
}
