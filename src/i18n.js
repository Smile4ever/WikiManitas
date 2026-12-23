import { invoke } from '@tauri-apps/api/core';
// De tien meest gesproken talen (Ethnologue 2026) en het Nederlands. De Nederlandse tekst is de sleutel.
export const TALEN = [['nl', 'Nederlands'], ['en', 'English'], ['zh', '中文'], ['hi', 'हिन्दी'], ['es', 'Español'], ['ar', 'العربية'], ['fr', 'Français'], ['bn', 'বাংলা'], ['pt', 'Português'], ['id', 'Bahasa Indonesia'], ['ur', 'اردو']];
const LOK = { nl: 'nl-BE', en: 'en-GB', zh: 'zh-CN', hi: 'hi-IN', es: 'es-ES', ar: 'ar', fr: 'fr-FR', bn: 'bn-BD', pt: 'pt-PT', id: 'id-ID', ur: 'ur-PK' };
// Alleen de gekozen taal wordt geladen.
const BESTANDEN = import.meta.glob('./talen/*.json', { import: 'default' });
export let taal = 'nl';
export let LOKAAL = 'nl-BE';
let woorden = {};
let patronen = [];

const vul = (s, a) => s.replace(/\{(\d+)\}/g, (_, i) => a[i] ?? '');
/** Vertaalt een tekst uit de schermen. Ontbreekt een vertaling, dan blijft het Nederlands staan. */
export const t = (k, ...a) => vul(woorden[k] || k, a);
/** Tekst die op Wikipedia terechtkomt en dus Nederlands blijft. */
export const nl = (s) => s;
/** Vertaalt een melding uit de kern, die al ingevuld binnenkomt: heel, of anders per zin. */
export function vb(s, diep = 0) {
  if (taal === 'nl' || typeof s !== 'string' || !s || diep > 3) return s;
  if (woorden[s]) return woorden[s];
  for (const [r, k] of patronen) {
    const m = r.exec(s);
    if (m) return vul(woorden[k], m.slice(1).map((x) => vb(x, diep + 1)));
  }
  const zinnen = s.split(/(?<=[.!?:]) (?=\S)/);
  return zinnen.length > 1 ? zinnen.map((z) => vb(z, diep + 1)).join(' ') : s;
}
/** Bewaart de taal en laadt de schermen opnieuw. */
export async function kiesTaal(k) {
  await invoke('bewaar_instellingen', { nieuw: { ...(await invoke('instellingen')), taal: k } });
  location.reload();
}
export async function laadTaal() {
  const w = (await invoke('instellingen').catch(() => null))?.taal;
  const systeem = (navigator.language || 'nl').slice(0, 2).toLowerCase();
  const kan = (x) => TALEN.some((y) => y[0] === x);
  taal = kan(w) ? w : kan(systeem) ? systeem : 'en';
  LOKAAL = LOK[taal];
  document.documentElement.lang = taal;
  document.documentElement.dir = ['ar', 'ur'].includes(taal) ? 'rtl' : 'ltr';
  await invoke('schermtaal', { taal }).catch(() => {});
  if (taal === 'nl') return;
  woorden = await BESTANDEN[`./talen/${taal}.json`]();
  // Langste vaste tekst eerst: het meest specifieke patroon wint.
  patronen = Object.keys(woorden).filter((k) => /\{\d+\}/.test(k) && /\p{L}{3}/u.test(k.replace(/\{\d+\}/g, '')))
    .sort((a, b) => b.replace(/\{\d+\}/g, '').length - a.replace(/\{\d+\}/g, '').length)
    .map((k) => [new RegExp(`^${k.split(/\{\d+\}/).map((x) => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('([\\s\\S]*?)')}$`), k]);
}
