import enWindows from '../locales/en.windows.json';
import en from '../locales/en.json';
import nlWindows from '../locales/nl.windows.json';
import nl from '../locales/nl.json';
import ukWindows from '../locales/uk.windows.json';
import uk from '../locales/uk.json';

export type Key = keyof typeof en;
export type Table = Record<Key, string>;
export type Lang = 'uk' | 'nl' | 'en';
export type Os = 'macos' | 'windows';

/** In the order of the picker; each language is named in itself, so anyone can find theirs. */
export const LANGUAGES: [Lang, string][] = [
  ['uk', 'Українська'],
  ['nl', 'Nederlands'],
  ['en', 'English'],
];

export type ThemeChoice = 'system' | 'dark' | 'light';

export function themes(t: Table): [ThemeChoice, string][] {
  return [
    ['system', t.themeSystem],
    ['dark', t.themeDark],
    ['light', t.themeLight],
  ];
}

const TABLES: Record<Lang, { base: Table; windows: Partial<Table> }> = {
  uk: { base: uk, windows: ukWindows },
  nl: { base: nl, windows: nlWindows },
  en: { base: en, windows: enWindows },
};

/** Windows texts override only the keys that name Mac things (Dock, menu bar). */
export function tableFor(lang: string, os: Os = 'macos'): Table {
  const { base, windows } = TABLES[lang as Lang] ?? TABLES.en;
  return os === 'windows' ? { ...base, ...windows } : base;
}

export function format(table: Table, key: Key, vars: Record<string, string> = {}): string {
  return table[key].replace(/\{(\w+)\}/g, (_, name: string) => vars[name] ?? `{${name}}`);
}
