import type { Api, Settings, Status } from './api.ts';

/** Lets the screens be opened with `pnpm dev` in a plain browser, without the Tauri shell. */
export function mockApi(): Api {
  let settings: Settings = {
    autostart: true,
    showInDock: false,
    notifyOnConnect: true,
    naturalScroll: true,
    autoUpdate: false,
    betaUpdates: false,
    language: 'en',
    theme: 'system',
  };
  let devices = [
    { key: 'a', name: 'iPhone', connected: true, lastSeenMs: Date.now() },
    { key: 'b', name: 'Pixel 8', connected: false, lastSeenMs: Date.now() - 86_400_000 },
  ];
  let accessibility = false;
  const started = Date.now();
  const qr = Array.from({ length: 21 * 21 }, (_, i) => ((i * 7919) % 13 < 6 ? 1 : 0));
  const qrSvg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 21 21">${qr
    .map((on, i) => (on ? `<rect x="${i % 21}" y="${Math.floor(i / 21)}" width="1" height="1"/>` : ''))
    .join('')}</svg>`;
  return {
    async status(withPair): Promise<Status> {
      const age = Date.now() - started;
      return {
        lang: settings.language,
        os: new URLSearchParams(location.search).get('os') === 'windows' ? 'windows' : 'macos',
        address: 'rc4-macbook.local:47800',
        pair: withPair ? { url: 'http://192.168.1.10:47800/#pair=demo', qrSvg, expiresAtMs: started + 120_000 } : null,
        devices,
        paused: false,
        asking: age > 4000 && age < 9000 ? { name: 'iPhone', code: '4821' } : null,
        pairedName: age >= 9000 ? 'iPhone' : null,
        perms: { accessibility, screen: false },
        settings,
      };
    },
    async newCode() {},
    async openPermission() {
      accessibility = true;
    },
    async hideWindow() {},
    async revoke(key) {
      devices = devices.filter((d) => d.key !== key);
    },
    async setSettings(next) {
      settings = next;
    },
    async pairPhone() {
      location.hash = '#pair';
      location.reload();
    },
    onChanged() {},
  };
}
