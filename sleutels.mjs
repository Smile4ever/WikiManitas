// Verzamelt alle vertaalbare teksten: uit de schermen, uit src/*.js en de meldingen van de kern (i18n-kern.txt).
// node sleutels.mjs          controleert of elke taal volledig is
// node sleutels.mjs lijst    toont de genummerde lijst
import { readFileSync as lees, readdirSync } from 'node:fs';
import { vertaal, sleutels } from './i18n-plugin.js';
// Eigennamen en codes die in elke taal gelijk zijn.
const VAST = new Set(['WikiManitas', 'handy tools for Wikipedia editors', 'Wikidata', 'Wikipedia', 'AI', 'Esc', 'Regex', 'InternetArchiveBot', 'Gebruiker@wikimanitas', 'en: {0}', 'AI: {0}', 'Pagina ', 'nlwiki-…-pages-articles.xml.bz2']);
for (const f of readdirSync('src').filter((x) => x.endsWith('.svelte')).sort()) vertaal(lees(`src/${f}`, 'utf8'), f);
for (const m of lees('src/tabs.svelte.js', 'utf8').matchAll(/\b_t\('((?:[^'\\]|\\.)*)'/g)) sleutels.set(m[1], 'tabs');
export const lijst = [...new Set([...sleutels.keys(), ...lees('i18n-kern.txt', 'utf8').split('\n').filter(Boolean)])].filter((k) => !VAST.has(k));
if (process.argv[2] === 'lijst') lijst.forEach((k, i) => console.log(i + 1, k));
else if (process.argv[1]?.endsWith('sleutels.mjs')) {
  let mis = 0;
  for (const f of readdirSync('src/talen')) {
    const w = JSON.parse(lees(`src/talen/${f}`, 'utf8'));
    const g = (s) => (s.match(/\{\d+\}/g) ?? []).sort().join();
    const weg = lijst.filter((k) => !w[k]), fout = lijst.filter((k) => w[k] && g(k) !== g(w[k]));
    mis += weg.length + fout.length;
    console.log(f, `${lijst.length - weg.length} van ${lijst.length}`, weg.length ? `ontbreekt: ${weg.slice(0, 5).join(' / ')}` : '', fout.length ? `verkeerde invulplaatsen: ${fout.slice(0, 5).join(' / ')}` : '');
  }
  process.exit(mis ? 1 : 0);
}
