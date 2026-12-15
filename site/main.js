const REPO = 'https://github.com/MykhailoBovtriuk/rc4';
const BUILDS = {
  mac: { os: 'mac', file: 'rc4-macos.dmg', label: 'Download for macOS', note: 'Works on Apple Silicon and Intel.' },
  x64: { os: 'win', file: 'rc4-windows-x64-setup.exe', label: 'Download for Windows', note: '64-bit, for Windows 10 and 11.' },
  arm64: { os: 'win', file: 'rc4-windows-arm64-setup.exe', label: 'Download for Windows', note: 'ARM, for Windows 10 and 11.' },
  x86: { os: 'win', file: 'rc4-windows-x86-setup.exe', label: 'Download for Windows', note: '32-bit, for Windows 10 and 11.' },
};
const $ = (id) => document.getElementById(id);

/** A build key, 'linux', 'phone', or null when the system is unknown. */
async function detect() {
  const ua = navigator.userAgent;
  // iPadOS says it is a Mac; only the touch points give it away.
  if (/iPhone|iPad|iPod|Android/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) return 'phone';
  if (/Macintosh/.test(ua)) return 'mac';
  if (/Linux|X11|CrOS/.test(ua)) return 'linux';
  if (!/Windows/.test(ua)) return null;
  // Only Chromium tells the architecture; elsewhere 64-bit is the safe guess.
  const cpu = await navigator.userAgentData?.getHighEntropyValues?.(['architecture', 'bitness', 'wow64']).catch(() => null);
  if (cpu?.architecture === 'arm') return 'arm64';
  return cpu?.bitness === '32' && !cpu.wow64 ? 'x86' : 'x64';
}

/** The newest release, 'none' before the first one, or null when GitHub did not answer. */
async function latest() {
  try {
    const res = await fetch('https://api.github.com/repos/MykhailoBovtriuk/rc4/releases/latest');
    if (res.status === 404) return 'none';
    return res.ok ? await res.json() : null;
  } catch {
    return null;
  }
}

function showSystem(system) {
  const build = BUILDS[system];
  document.querySelector(`[data-os="${build?.os ?? system}"]`)?.classList.add('yours');
  document.querySelector(`.file[data-build="${system}"]`)?.classList.add('yours');
  if (build) {
    $('primary').href = document.querySelector(`[data-build="${system}"]`).href;
    $('primary-label').textContent = build.label;
    $('primary-note').textContent = `${build.note} Free and open source.`;
  } else if (system === 'linux') {
    $('primary-label').textContent = 'See what is available';
    $('primary-note').textContent = 'The Linux version is in progress. rc4 runs on macOS and Windows for now.';
  } else if (system === 'phone') {
    $('primary-label').textContent = 'See versions';
    $('primary-note').textContent = 'rc4 installs on the computer. Open this page on your Mac or PC to download it.';
  }
}

function showRelease(release, system) {
  // Without an answer (60 anonymous API calls an hour per IP) the static links still work.
  if (!release) return;
  const none = release === 'none';
  for (const link of document.querySelectorAll('[data-build]')) {
    const asset = none ? null : release.assets.find((a) => a.name === BUILDS[link.dataset.build].file);
    link.href = asset?.browser_download_url ?? (none ? `${REPO}/releases` : release.html_url);
    const size = link.matches('.file') && asset && link.querySelector('span');
    if (size) size.textContent = `${Math.round(asset.size / 1e6)} MB`;
  }
  const build = BUILDS[system];
  if (build) $('primary').href = document.querySelector(`[data-build="${system}"]`).href;
  if (none) {
    $('release').textContent = 'The first version is not out yet. These buttons open the releases page until it is.';
    if (build) $('primary-note').textContent = 'The first version is not out yet. Until then this button opens the releases page.';
    return;
  }
  const version = release.tag_name.replace(/^v/, '');
  $('release').textContent = `Version ${version}, straight from GitHub.`;
  if (build) $('primary-note').textContent = `Version ${version}. ${build.note}`;
}

function setUpTabs() {
  const tabs = [...document.querySelectorAll('[role="tab"]')];
  const select = (tab) => {
    for (const t of tabs) {
      t.setAttribute('aria-selected', String(t === tab));
      t.tabIndex = t === tab ? 0 : -1;
    }
    $('screen-img').src = `assets/${tab.dataset.shot}.webp`;
    $('screen-img').alt = tab.dataset.alt;
    $('screen').setAttribute('aria-labelledby', tab.id);
  };
  for (const [i, tab] of tabs.entries()) {
    tab.addEventListener('click', () => select(tab));
    tab.addEventListener('keydown', (e) => {
      const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
      if (!step) return;
      e.preventDefault();
      const next = tabs[(i + step + tabs.length) % tabs.length];
      select(next);
      next.focus();
    });
  }
}

function setUpPicker() {
  const picker = $('picker');
  document.addEventListener('click', (e) => {
    if (!picker.contains(e.target) || e.target.closest('a')) picker.open = false;
  });
  picker.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    picker.open = false;
    picker.querySelector('summary').focus();
  });
}

setUpTabs();
setUpPicker();
const system = detect();
system.then(showSystem);
Promise.all([latest(), system]).then(([release, s]) => showRelease(release, s));
