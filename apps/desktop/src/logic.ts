import type { Device, Settings, Status, Switch } from './api.ts';
import { format, type Os, type Table } from './i18n.ts';

export type Step = 'access' | 'phone' | 'done';

/** Windows needs no permission for input, so it has no access step. */
export function stepsFor(os: Os): Step[] {
  return os === 'windows' ? ['phone', 'done'] : ['access', 'phone', 'done'];
}

/** Opens on permissions every time, so the person sees what is granted before the QR. */
export function initialStep(hash: string, os: Os = 'macos'): Step {
  return hash === '#pair' ? 'phone' : stepsFor(os)[0]!;
}

export function nextStep(step: Step, s: Status): Step {
  if (s.asking) return 'phone';
  if (s.pairedName) return 'done';
  return step;
}

/** The Dock exists only on the Mac. Update switches live in their own group. */
export function generalSwitches(os: Os): Switch[] {
  const all: Switch[] = ['autostart', 'showInDock', 'notifyOnConnect', 'naturalScroll'];
  return all.filter((k) => k !== 'showInDock' || os === 'macos');
}

/** Beta versions are a choice within automatic updates, so the switch appears only with them. */
export function updateSwitches(s: Settings): Switch[] {
  return s.autoUpdate ? ['autoUpdate', 'betaUpdates'] : ['autoUpdate'];
}

/** What the closed «Updates» row says about its switches. */
export function updateSummary(s: Settings, t: Table): string {
  if (!s.autoUpdate) return t.updatesManual;
  return s.betaUpdates ? t.updatesAutoBeta : t.updatesAuto;
}

const DAY = 86_400_000;

export function lastSeen(ms: number, now: number, t: Table, lang: string): string {
  if (now - ms < 120_000) return t.now;
  const time = new Intl.DateTimeFormat(lang, { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' }).format(ms);
  const startOfToday = new Date(now).setHours(0, 0, 0, 0);
  if (ms >= startOfToday) return format(t, 'todayAt', { time });
  if (ms >= startOfToday - DAY) return format(t, 'yesterdayAt', { time });
  return new Intl.DateTimeFormat(lang, { day: 'numeric', month: 'short' }).format(ms);
}

export function osGuess(name: string): string {
  if (/iphone|ipad/i.test(name)) return 'iOS';
  if (/pixel|android|galaxy|samsung/i.test(name)) return 'Android';
  return '';
}

export function deviceMeta(d: Device, now: number, t: Table, lang: string): string {
  const when = d.connected ? t.connectedNow : format(t, 'lastSeen', { when: lastSeen(d.lastSeenMs, now, t, lang) });
  return [osGuess(d.name), when].filter(Boolean).join(' · ');
}

/** A whole percent of the announced size; null when the server announced none. */
export function percent(done: number, total: number | null): number | null {
  if (!total) return null;
  return Math.min(100, Math.floor((done / total) * 100));
}

export type Section = 'devices' | 'general' | 'perms' | 'unlock';

/** `#settings/general` opens the update offer; anything else opens on devices. */
export function initialSection(hash: string): Section {
  return hash === '#settings/general' ? 'general' : 'devices';
}
