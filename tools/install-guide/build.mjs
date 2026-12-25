#!/usr/bin/env node
// Usage: node tools/install-guide/build.mjs [--check]
// Turns the texts next to this file into site/install/*.html. Each page carries its own styles,
// because the site also saves it next to the installer and it has to open without a network.
import { readFileSync, writeFileSync } from 'node:fs';

const SITE = 'https://mykhailobovtriuk.github.io/rc4/';
const SYSTEMS = { windows: 'Windows', mac: 'Mac' };
const LANGUAGES = {
  uk: { name: 'Українська', section: 'Розділ', save: 'Зберегти інструкцію', site: 'Сайт rc4' },
  nl: { name: 'Nederlands', section: 'Deel', save: 'Handleiding opslaan', site: 'rc4-site' },
  en: { name: 'English', section: 'Section', save: 'Save the guide', site: 'rc4 site' },
};

const fileName = (system, language) => `rc4-install-${system}-${language}.html`;
const escape = (s) => s.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');

/** **bold**, `code` and [[W1]], a link to a section of the same page. */
function inline(text, sectionWord) {
  return escape(text)
    .replace(/\*\*(.+?)\*\*/g, '<b>$1</b>')
    .replace(/`(.+?)`/g, '<code>$1</code>')
    .replace(/\[\[(\w+)\]\]/g, (_, id) => `<a href="#${id.toLowerCase()}">${sectionWord} ${id}</a>.`);
}

/** Blocks are separated by empty lines: headings, "1." and "-" lists, paragraphs. */
function toHtml(source, sectionWord) {
  const line = (text) => inline(text, sectionWord);
  const list = (tag, lines, marker) =>
    `<${tag}>\n${lines.map((l) => `<li>${line(l.replace(marker, ''))}</li>`).join('\n')}\n</${tag}>`;
  return source
    .trim()
    .split(/\n{2,}/)
    .map((block) => {
      const lines = block.split('\n');
      if (block.startsWith('# ')) return `<h1>${line(block.slice(2))}</h1>`;
      if (block.startsWith('## ')) {
        const id = block.match(/^## ([WM]\d)\./)?.[1].toLowerCase() ?? 'short';
        return `<h2 id="${id}">${line(block.slice(3))}</h2>`;
      }
      if (block.startsWith('1. ')) return list('ol', lines, /^\d+\. /);
      if (block.startsWith('- ')) return list('ul', lines, /^- /);
      return `<p>${line(lines.join(' '))}</p>`;
    })
    .join('\n');
}

function page(system, language) {
  const source = readFileSync(new URL(`${system}.${language}.md`, import.meta.url), 'utf8');
  const words = LANGUAGES[language];
  const link = (s, l, text, current) =>
    current ? `<b aria-current="page">${text}</b>` : `<a href="${SITE}install/${fileName(s, l)}">${text}</a>`;
  const systems = Object.entries(SYSTEMS).map(([s, name]) => link(s, language, name, s === system));
  const languages = Object.entries(LANGUAGES).map(([l, { name }]) => link(system, l, name, l === language));
  return `<!doctype html>
<!-- Made by tools/install-guide/build.mjs from ${system}.${language}.md. Edit that file, not this one. -->
<html lang="${language}">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>${escape(source.match(/^# (.+)/)[1])}</title>
<meta name="color-scheme" content="dark" />
<style>
body { margin: 0; background: #0d0e11; color: #c9cdd4; font: 400 17px/1.6 Inter, system-ui, sans-serif; }
main, nav { width: min(46rem, 100% - 2.5rem); margin-inline: auto; }
nav { display: flex; flex-wrap: wrap; gap: 0.5rem 1.25rem; padding-block: 1.25rem; border-bottom: 1px solid #2a2e36; font-size: 0.95rem; }
main { padding-bottom: 5rem; }
a { color: #ffb547; }
h1, h2, b { color: #f2f3f5; }
h1 { margin: 2.5rem 0 1rem; font-size: clamp(1.8rem, 5vw, 2.6rem); line-height: 1.12; letter-spacing: -0.025em; }
h2 { margin: 3rem 0 0.75rem; font-size: 1.4rem; line-height: 1.25; scroll-margin-top: 1rem; }
#short + ol { padding-block: 1.25rem; padding-right: 1.25rem; border-radius: 16px; background: #17191e; }
ol, ul { padding-left: 2.25rem; }
li { margin-block: 0.6rem; }
li::marker { color: #ffb547; font-weight: 700; }
code { padding: 0.1rem 0.35rem; border-radius: 6px; background: #20232a; color: #f2f3f5; font-size: 0.88em; overflow-wrap: anywhere; }
.save { margin-left: auto; font-weight: 700; }
@media print { body { background: #fff; color: #000; } h1, h2, b, code { color: #000; } code, #short + ol { background: none; } nav { display: none; } }
</style>
</head>
<body>
<nav>
<a href="${SITE}">${words.site}</a>
${systems.join('\n')}
${languages.join('\n')}
<a class="save" href="${fileName(system, language)}" download>${words.save}</a>
</nav>
<main>
${toHtml(source, words.section)}
</main>
</body>
</html>
`;
}

const check = process.argv.includes('--check');
let stale = false;
for (const system of Object.keys(SYSTEMS)) {
  for (const language of Object.keys(LANGUAGES)) {
    const target = new URL(`../../site/install/${fileName(system, language)}`, import.meta.url);
    const html = page(system, language);
    if (!check) writeFileSync(target, html);
    else if (readFileSync(target, 'utf8') !== html) {
      stale = true;
      console.error(`${fileName(system, language)} is out of date: run node tools/install-guide/build.mjs`);
    }
  }
}
if (stale) process.exit(1);
