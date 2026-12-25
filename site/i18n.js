import nl from './lang/nl.js';
import uk from './lang/uk.js';

// index.html holds the English text, and that text is the key into the other languages.
const LANGUAGES = { uk, nl, en: {} };
const STORAGE_KEY = 'rc4-language';
const ATTRIBUTES = ['alt', 'aria-label', 'data-alt', 'content'];

let language = 'en';

/** The language the page shows now: 'uk', 'nl' or 'en'. */
export const currentLanguage = () => language;

export function t(english, values = {}) {
  const text = LANGUAGES[language][english] ?? english;
  return text.replace(/\{(\w+)\}/g, (_, name) => values[name]);
}

/** Every piece of English text on the page, with a way to replace it. */
function collect() {
  const found = [];
  const walker = document.createTreeWalker(document.documentElement, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    const [, before, text, after] = node.data.match(/^(\s*)([\s\S]*?)(\s*)$/);
    if (!text || node.parentElement.closest('script, style, #language')) continue;
    found.push({ english: text.replace(/\s+/g, ' '), write: (s) => (node.data = before + s + after) });
  }
  for (const name of ATTRIBUTES) {
    const selector = name === 'content' ? 'meta[name="description"]' : `[${name}]`;
    for (const el of document.querySelectorAll(selector)) {
      found.push({ english: el.getAttribute(name), write: (s) => el.setAttribute(name, s) });
    }
  }
  return found;
}

// Storage throws when the browser blocks site data; the switcher still works then, for this visit only.
function savedLanguage() {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
}

function saveLanguage() {
  try {
    localStorage.setItem(STORAGE_KEY, language);
  } catch {}
}

/** Shows the saved language, English at first, and calls `onChange` after every switch. */
export function setUpLanguage(onChange) {
  const picker = document.getElementById('language');
  const texts = collect();
  const show = (next) => {
    language = Object.hasOwn(LANGUAGES, next) ? next : 'en';
    document.documentElement.lang = language;
    picker.value = language;
    for (const { english, write } of texts) write(t(english));
    onChange();
  };
  show(savedLanguage());
  picker.hidden = false;
  picker.addEventListener('change', () => {
    show(picker.value);
    saveLanguage();
  });
}
