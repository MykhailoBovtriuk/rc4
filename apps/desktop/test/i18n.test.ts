import { describe, expect, it } from 'vitest';
import enWindows from '../locales/en.windows.json';
import { LANGUAGES, tableFor, themes, type Key } from '../src/i18n.ts';

const en = tableFor('en');
const placeholders = (s: string) => (s.match(/\{\w+\}/g) ?? []).toSorted();

describe('languages', () => {
  it('are offered in the agreed order under their own names', () => {
    expect(LANGUAGES).toEqual([
      ['uk', 'Українська'],
      ['nl', 'Nederlands'],
      ['en', 'English'],
    ]);
  });
  it('fall back to English for an unknown tag', () => {
    expect(tableFor('xx')).toEqual(en);
  });
});

describe('themes', () => {
  it('are offered with the system one first, in the chosen language', () => {
    expect(themes(tableFor('uk'))).toEqual([
      ['system', 'Системна'],
      ['dark', 'Темна'],
      ['light', 'Світла'],
    ]);
  });
});

describe.each(['uk', 'nl'])('%s texts', (lang) => {
  it.each(['macos', 'windows'] as const)('match the English keys and placeholders on %s', (os) => {
    const table = tableFor(lang, os);
    const english = tableFor('en', os);
    expect(Object.keys(table).toSorted()).toEqual(Object.keys(english).toSorted());
    for (const key of Object.keys(english) as Key[]) {
      expect(placeholders(table[key]), key).toEqual(placeholders(english[key]));
    }
  });
  it('are translated', () => {
    expect(tableFor(lang).settingsTitle).not.toBe(en.settingsTitle);
  });
  it('replace the same Mac words on Windows', () => {
    for (const key of Object.keys(enWindows) as Key[]) {
      expect(tableFor(lang, 'windows')[key], key).not.toBe(tableFor(lang, 'macos')[key]);
    }
  });
});
