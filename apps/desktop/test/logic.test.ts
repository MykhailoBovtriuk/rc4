import { describe, expect, it } from 'vitest';
import { deviceMeta, generalSwitches, updateSummary, updateSwitches, initialSection, initialStep, lastSeen, nextStep, osGuess, percent, stepsFor } from '../src/logic.ts';
import type { Status } from '../src/api.ts';
import { tableFor } from '../src/i18n.ts';

const base: Status = {
  lang: 'en',
  version: '0.0.3',
  updatedTo: null,
  update: null,
  os: 'macos',
  address: 'rc4-desk.local:47800',
  logPath: '/Users/me/Library/Logs/rc4/rc4.log',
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
    expect(generalSwitches('macos')).toEqual(['autostart', 'showInDock', 'notifyOnConnect', 'naturalScroll']);
  });
  it('has no Dock switch on Windows', () => {
    expect(generalSwitches('windows')).not.toContain('showInDock');
  });
});

describe('update progress', () => {
  it('is a whole percent of the announced size', () => {
    expect(percent(0, 1000)).toBe(0);
    expect(percent(426, 1000)).toBe(42);
    expect(percent(1000, 1000)).toBe(100);
  });
  it('is unknown without a size and never passes 100', () => {
    expect(percent(500, null)).toBeNull();
    expect(percent(500, 0)).toBeNull();
    expect(percent(1200, 1000)).toBe(100);
  });
});

describe('settings section', () => {
  it('opens on devices, or on general when an update is offered', () => {
    expect(initialSection('#settings')).toBe('devices');
    expect(initialSection('#settings/general')).toBe('general');
    expect(initialSection('#settings/nonsense')).toBe('devices');
  });
});

describe('updates group', () => {
  it('offers beta versions only with automatic updates', () => {
    expect(updateSwitches(base.settings)).toEqual(['autoUpdate']);
    expect(updateSwitches({ ...base.settings, autoUpdate: true })).toEqual(['autoUpdate', 'betaUpdates']);
  });
  it('sums up the switches in its closed row', () => {
    expect(updateSummary(base.settings, en)).toBe('Manual');
    expect(updateSummary({ ...base.settings, autoUpdate: true }, en)).toBe('Automatic');
    expect(updateSummary({ ...base.settings, autoUpdate: true, betaUpdates: true }, en)).toBe('Automatic, with betas');
  });
});
