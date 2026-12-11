import { describe, expect, it } from 'vitest';
import { en } from '../src/lib/i18n/en.ts';
import { format, pickLocale } from '../src/lib/i18n/index.ts';
import { uk } from '../src/lib/i18n/uk.ts';

describe('i18n', () => {
  it('picks Ukrainian when any preferred language is Ukrainian', () => {
    expect(pickLocale(['uk-UA'])).toBe('uk');
    expect(pickLocale(['de', 'uk'])).toBe('uk');
    expect(pickLocale(['de'])).toBe('en');
    expect(pickLocale([])).toBe('en');
  });

  it('fills placeholders', () => {
    expect(format(en, 'desktopOf', { current: 2, total: 4 })).toBe('Desktop 2 of 4');
  });

  it('has every English key in Ukrainian', () => {
    expect(Object.keys(uk).toSorted()).toEqual(Object.keys(en).toSorted());
  });
});
