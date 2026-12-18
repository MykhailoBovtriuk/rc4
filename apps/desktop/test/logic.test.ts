import { describe, expect, it } from 'vitest';
import { deviceMeta, generalSwitches, initialStep, lastSeen, nextStep, osGuess, stepsFor } from '../src/logic.ts';
import type { Status } from '../src/api.ts';
import { tableFor } from '../src/i18n.ts';

const base: Status = {
  lang: 'en',
  os: 'macos',
  address: 'rc4-desk.local:47800',
  pair: null,
  devices: [],
  paused: false,
  asking: null,
  pairedName: null,
  perms: { accessibility: true, screen: false },
  settings: { autostart: true, showInDock: false, notifyOnConnect: true, naturalScroll: true, autoUpdate: false, betaUpdates: false, language: 'en', theme: 'system' },
};
const en = tableFor('en');
const uk = tableFor('uk');
const at = (y: number, m: number, d: number, h: number, min: number) => new Date(y, m, d, h, min).getTime();

describe('windows texts', () => {
  it('replace the Mac words', () => {
    expect(tableFor('en', 'windows').autostart).toBe('Start with Windows');
    expect(tableFor('uk', 'windows').autostart).toBe('Запускати разом із Windows');
    expect(tableFor('en', 'macos').autostart).toBe('Start with the Mac');
  });
});

describe('steps', () => {
  it('starts on permissions, granted or not', () => {
    expect(initialStep('')).toBe('access');
  });
  it('opens on the QR when the menu asked to connect a phone', () => {
    expect(initialStep('#pair')).toBe('phone');
  });
  it('skips permissions on Windows, which asks for none', () => {
    expect(initialStep('', 'windows')).toBe('phone');
    expect(stepsFor('windows')).toEqual(['phone', 'done']);
    expect(stepsFor('macos')).toEqual(['access', 'phone', 'done']);
  });
  it('moves to done when a phone connected during this run', () => {
    expect(nextStep('phone', { ...base, pairedName: 'iPhone' })).toBe('done');
    expect(nextStep('phone', base)).toBe('phone');
    expect(nextStep('access', base)).toBe('access');
  });
  it('jumps to the code whenever a phone asks, even from done', () => {
    const asking = { ...base, asking: { name: 'iPhone', code: '1234' } };
    expect(nextStep('access', asking)).toBe('phone');
    expect(nextStep('done', asking)).toBe('phone');
  });
});

describe('lastSeen', () => {
  const now = at(2026, 11, 11, 22, 0);
  it('says now within two minutes', () => {
    expect(lastSeen(now - 60_000, now, en, 'en')).toBe('now');
  });
  it('says today and yesterday with the time', () => {
    expect(lastSeen(at(2026, 11, 11, 21, 14), now, en, 'en')).toBe('today at 21:14');
    expect(lastSeen(at(2026, 11, 10, 21, 14), now, uk, 'uk')).toBe('учора о 21:14');
  });
  it('uses a short date for older days', () => {
    const t = at(2026, 11, 8, 9, 5);
    expect(lastSeen(t, now, en, 'en')).toBe(new Intl.DateTimeFormat('en', { day: 'numeric', month: 'short' }).format(t));
  });
});

describe('devices', () => {
  it('guesses the phone system from its name', () => {
    expect(osGuess('iPhone')).toBe('iOS');
    expect(osGuess('Pixel 8')).toBe('Android');
    expect(osGuess('Phone')).toBe('');
  });
  it('builds the row subtitle', () => {
    const now = at(2026, 11, 11, 22, 0);
    expect(deviceMeta({ key: 'a', name: 'iPhone', connected: true, lastSeenMs: now }, now, uk, 'uk')).toBe('iOS · підключено зараз');
    expect(deviceMeta({ key: 'b', name: 'Pixel 8', connected: false, lastSeenMs: at(2026, 11, 10, 21, 14) }, now, en, 'en')).toBe(
      'Android · last seen yesterday at 21:14',
    );
  });
});

describe('general switches', () => {
  it('offers beta versions only under automatic updates', () => {
    expect(generalSwitches('macos', base.settings)).toEqual(['autostart', 'showInDock', 'notifyOnConnect', 'naturalScroll', 'autoUpdate']);
    expect(generalSwitches('macos', { ...base.settings, autoUpdate: true }).at(-1)).toBe('betaUpdates');
  });
  it('has no Dock switch on Windows', () => {
    expect(generalSwitches('windows', base.settings)).not.toContain('showInDock');
  });
});
