import type { Lang, Os, ThemeChoice } from './i18n.ts';

export type Perms = { accessibility: boolean; screen: boolean };
export type Settings = {
  autostart: boolean;
  showInDock: boolean;
  notifyOnConnect: boolean;
  naturalScroll: boolean;
  autoUpdate: boolean;
  betaUpdates: boolean;
  language: Lang;
  theme: ThemeChoice;
};
export type Switch = Exclude<keyof Settings, 'language' | 'theme'>;
export type Device = { key: string; name: string; connected: boolean; lastSeenMs: number };
export type Pair = { url: string; qrSvg: string; expiresAtMs: number };
export type Status = {
  lang: string;
  os: Os;
  address: string;
  pair: Pair | null;
  devices: Device[];
  paused: boolean;
  asking: { name: string; code: string } | null;
  /** Name of the phone that paired while this window was open. */
  pairedName: string | null;
  perms: Perms;
  settings: Settings;
};

export type Api = {
  status(withPair: boolean): Promise<Status>;
  newCode(): Promise<void>;
  openPermission(name: 'accessibility' | 'screen'): Promise<void>;
  hideWindow(): Promise<void>;
  revoke(key: string): Promise<void>;
  setSettings(settings: Settings): Promise<void>;
  pairPhone(): Promise<void>;
  onChanged(cb: () => void): void;
};

type Internals = { invoke(cmd: string, args?: Record<string, unknown>): Promise<unknown> };

export async function connect(): Promise<Api> {
  const internals = (window as unknown as { __TAURI_INTERNALS__?: Internals }).__TAURI_INTERNALS__;
  if (!internals) return (await import('./mock.ts')).mockApi();
  const { invoke } = await import('@tauri-apps/api/core');
  const { listen } = await import('@tauri-apps/api/event');
  return {
    status: (withPair) => invoke<Status>('status', { withPair }),
    newCode: () => invoke('new_code'),
    openPermission: (name) => invoke('open_permission', { name }),
    hideWindow: () => invoke('hide_window'),
    revoke: (key) => invoke('revoke', { key }),
    setSettings: (settings) => invoke('set_settings', { settings }),
    pairPhone: () => invoke('pair_phone'),
    onChanged: (cb) => void listen('rc4://changed', cb),
  };
}
