import type { Api, Settings, Status } from './api.ts';

const DEFAULTS: Settings = {
  autostart: true,
  showInDock: false,
  notifyOnConnect: true,
  naturalScroll: true,
  autoUpdate: false,
  betaUpdates: false,
  language: 'en',
  theme: 'system',
};

/** Lets the screens be opened with `pnpm dev` in a plain browser, without the Tauri shell. */
export function mockApi(): Api {
  let settings: Settings = { ...DEFAULTS };
  let devices = demoDevices();
  let accessibility = false;
  const update = fakeUpdate();
  const started = Date.now();
  const qrSvg = fakeQr();
  return {
    async status(withPair): Promise<Status> {
      const age = Date.now() - started;
      return {
        lang: settings.language,
        version: '0.0.3',
        updatedTo: '0.0.3',
        update: update.now(),
        os: new URLSearchParams(location.search).get('os') === 'windows' ? 'windows' : 'macos',
        address: 'rc4-macbook.local:47800',
        logPath: '/Users/demo/Library/Logs/rc4/rc4.log',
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
    async openSettings() {
      location.hash = '#settings';
      location.reload();
    },
    async closeWindow() {
      window.close();
    },
    async installUpdate() {
      update.download(0);
    },
    skipUpdate: async () => void update.skip(),
    checkUpdates: () => update.check(),
    async openReleasePage() {},
    async openLogs() {},
    onChanged() {},
  };
}

const NOTES = [
  'Version in settings',
  'Update with a button and a progress bar',
  'Settings button in the first-run window',
  'Brightness slider on the phone',
  'Trackpad scroll strip',
  'Fix Windows start-up crash',
  'WebView2 bootstrapper in the setup',
];

/** Offers 0.0.4 and fakes a 40 MB download in about five seconds, then the install. */
function fakeUpdate() {
  const offer = { version: '0.0.4', notes: NOTES };
  let state: Status['update'] = { ...offer, phase: 'idle' };
  const total = 40_000_000;
  const download = (done: number) => {
    state = done >= total ? { ...offer, phase: 'installing' } : { ...offer, phase: 'downloading', done, total };
    if (done < total) setTimeout(() => download(done + 4_000_000), 500);
  };
  const check = async () => {
    await new Promise((r) => setTimeout(r, 800));
    state ??= { ...offer, phase: 'idle' };
    return offer.version;
  };
  return { now: () => state, download, skip: () => (state = null), check };
}

/** A QR-looking pattern; nothing scans it. */
function fakeQr(): string {
  const qr = Array.from({ length: 21 * 21 }, (_, i) => ((i * 7919) % 13 < 6 ? 1 : 0));
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 21 21">${qr
    .map((on, i) => (on ? `<rect x="${i % 21}" y="${Math.floor(i / 21)}" width="1" height="1"/>` : ''))
    .join('')}</svg>`;
}

function demoDevices() {
  return [
    { key: 'a', name: 'iPhone', connected: true, lastSeenMs: Date.now() },
    { key: 'b', name: 'Pixel 8', connected: false, lastSeenMs: Date.now() - 86_400_000 },
  ];
}
