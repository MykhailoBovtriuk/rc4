import { describe, expect, it, vi } from 'vitest';
import { en } from '../src/lib/i18n/en.ts';
import { type Key, format, locale, onLocale, setLocale, t } from '../src/lib/i18n/index.ts';
import { nl } from '../src/lib/i18n/nl.ts';
import { uk } from '../src/lib/i18n/uk.ts';

const placeholders = (s: string) => (s.match(/\{\w+\}/g) ?? []).toSorted();

describe('i18n', () => {
  it('speaks the language chosen on the computer and tells the screens about a change', () => {
    const seen = vi.fn();
    const stop = onLocale(seen);
    setLocale('nl');
    expect(locale()).toBe('nl');
    expect(t('volume')).toBe(nl.volume);
    setLocale('nl');
    expect(seen).toHaveBeenCalledTimes(1);
    setLocale('uk');
    expect(t('volume')).toBe(uk.volume);
    stop();
    setLocale('xx');
    expect(t('volume')).toBe(en.volume);
    expect(seen).toHaveBeenCalledTimes(2);
  });

  it('fills placeholders', () => {
    expect(format(en, 'desktopOf', { current: 2, total: 4 })).toBe('Desktop 2 of 4');
  });

  it.each([
    ['Ukrainian', uk],
    ['Dutch', nl],
  ])('has every English key and placeholder in %s', (_, table) => {
    expect(Object.keys(table).toSorted()).toEqual(Object.keys(en).toSorted());
    for (const key of Object.keys(en) as Key[]) expect(placeholders(table[key]), key).toEqual(placeholders(en[key]));
  });
});
