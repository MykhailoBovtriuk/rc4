// The installation guide: its links on the page, and its download together with the installer.
// The pages themselves are made by tools/install-guide/build.mjs.

import { currentLanguage } from './i18n.js';

const GUIDES = { mac: 'mac', win: 'windows' };

// The installer starts first: a browser may ask before it lets one click save two files.
const GUIDE_DELAY_MS = 1000;

const guideUrl = (guide) => `install/rc4-install-${guide}-${currentLanguage()}.html`;

/** Points the guide links at the shown language, and the one in the hero at the visitor's system. */
export function showGuides(os) {
  const own = GUIDES[os];
  document.querySelector('[data-guide-line]').hidden = !own;
  for (const link of document.querySelectorAll('[data-guide]')) link.href = guideUrl(link.dataset.guide || own || 'windows');
}

/** Saves the guide next to the installer. Links to the releases page and phones get no file. */
export function setUpGuideDownload(onComputer) {
  for (const link of document.querySelectorAll('[data-build], #primary')) {
    link.addEventListener('click', () => {
      if (!onComputer() || !/\.(dmg|exe)$/.test(link.href)) return;
      const guide = document.createElement('a');
      guide.href = guideUrl(link.href.endsWith('.dmg') ? 'mac' : 'windows');
      guide.download = '';
      setTimeout(() => guide.click(), GUIDE_DELAY_MS);
    });
  }
}
