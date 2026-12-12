import en from '../locales/en.json';
import uk from '../locales/uk.json';

export type Key = keyof typeof en;
export type Table = Record<Key, string>;
export type Lang = 'en' | 'uk';

export function tableFor(lang: string): Table {
  return lang === 'uk' ? uk : en;
}

export function format(table: Table, key: Key, vars: Record<string, string> = {}): string {
  return table[key].replace(/\{(\w+)\}/g, (_, name: string) => vars[name] ?? `{${name}}`);
}
