// Collects all translatable texts: from the screens, from src/*.js and the messages of the core (i18n-core.txt).
// node i18n-keys.mjs         checks whether every language is complete
// node i18n-keys.mjs list    shows the numbered list
import { readFileSync as read, readdirSync } from 'node:fs';
import { translate, keys } from './i18n-plugin.js';
// Names and codes that are the same in every language.
const FIXED = new Set(['%%quarry:{0}%%', '%%csv:{0}%%', 'WikiManitas', 'Google', 'Bing', 'DuckDuckGo', 'Wikidata', 'Wikipedia', 'AI', 'Esc', 'Regex', 'InternetArchiveBot', 'Internet Archive', 'Name@WikiManitas', 'claude-…', 'en: {0}', 'AI: {0}', 'enwiki-…-pages-articles.xml.bz2', 'enwiki', 'Example.jpg']);
for (const f of readdirSync('src').filter((x) => x.endsWith('.svelte')).sort()) translate(read(`src/${f}`, 'utf8'), f);
for (const f of ['tabs.svelte.js', 'newtask.js', 'keys.js', 'recipes.js', 'newsummary.js']) for (const m of read(`src/${f}`, 'utf8').matchAll(/\b_t\(\s*'((?:[^'\\]|\\.)*)'/g)) keys.set(m[1], 'tabs');
export const list = [...new Set([...keys.keys(), ...read('i18n-core.txt', 'utf8').split(/\r?\n/).filter(Boolean)])].filter((k) => !FIXED.has(k));
if (process.argv[2] === 'list') list.forEach((k, i) => console.log(i + 1, k));
else if (process.argv[1]?.endsWith('i18n-keys.mjs')) {
  let wrong = 0;
  // A translation without a text means that i18n-plugin.js misses that text, or that the text is gone.
  const all = new Set([...list, ...FIXED]);
  const slots = (s) => (s.match(/\{\d+\}/g) ?? []).sort().join();
  for (const f of readdirSync('src/languages')) {
    const w = JSON.parse(read(`src/languages/${f}`, 'utf8'));
    const missing = list.filter((k) => !w[k]), bad = Object.keys(w).filter((k) => slots(k) !== slots(w[k])), unused = Object.keys(w).filter((k) => !all.has(k));
    wrong += missing.length + bad.length + unused.length;
    console.log(f, `${list.length - missing.length} of ${list.length}`, missing.length ? `missing: ${missing.slice(0, 5).join(' / ')}` : '', bad.length ? `wrong placeholders: ${bad.slice(0, 5).join(' / ')}` : '', unused.length ? `translated but never shown: ${unused.slice(0, 5).join(' / ')}` : '');
  }
  process.exit(wrong ? 1 : 0);
}
