import enWindows from '../locales/en.windows.json';
import en from '../locales/en.json';
import ukWindows from '../locales/uk.windows.json';
import uk from '../locales/uk.json';

export type Key = keyof typeof en;
export type Table = Record<Key, string>;
export type Lang = 'en' | 'uk';
export type Os = 'macos' | 'windows';

/** Windows texts override only the keys that name Mac things (Dock, menu bar). */
export function tableFor(lang: string, os: Os = 'macos'): Table {
  const base = lang === 'uk' ? uk : en;
  if (os !== 'windows') return base;
  return { ...base, ...(lang === 'uk' ? ukWindows : enWindows) };
}

export function format(table: Table, key: Key, vars: Record<string, string> = {}): string {
  return table[key].replace(/\{(\w+)\}/g, (_, name: string) => vars[name] ?? `{${name}}`);
}
