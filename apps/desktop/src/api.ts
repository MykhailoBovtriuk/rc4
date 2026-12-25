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
/** A newer version and how far its update got. */
export type Update = { version: string; notes: string[] } & (
  | { phase: 'idle' }
  | { phase: 'downloading'; done: number; total: number | null }
  | { phase: 'installing' }
  | { phase: 'failed' }
);
export type Status = {
  lang: string;
  /** This build's version. */
  version: string;
  /** Set when this build is an update rc4 just installed. */
  updatedTo: string | null;
  update: Update | null;
  os: Os;
  address: string;
  /** Where rc4.log is on this computer. */
  logPath: string;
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
  openSettings(): Promise<void>;
  closeWindow(): Promise<void>;
  installUpdate(): Promise<void>;
  skipUpdate(): Promise<void>;
  /** The version found, or null when this one is the latest. */
  checkUpdates(): Promise<string | null>;
  openReleasePage(): Promise<void>;
  openLogs(): Promise<void>;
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
    openSettings: () => invoke('open_settings'),
    closeWindow: () => invoke('close_window'),
    installUpdate: () => invoke('install_update'),
    skipUpdate: () => invoke('skip_update'),
    checkUpdates: () => invoke<string | null>('check_updates'),
    openReleasePage: () => invoke('open_release_page'),
    openLogs: () => invoke('open_logs'),
    onChanged: (cb) => void listen('rc4://changed', cb),
  };
}
