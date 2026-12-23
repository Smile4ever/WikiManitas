import { invoke } from '@tauri-apps/api/core';
import { zeg } from './stand.svelte.js';
import { t as _t } from './i18n.js';
// Een tabblad is een plaats: soort, naam en enkele waarden. Alleen het actieve tabblad bestaat als scherm;
// de rest neemt zo goed als geen geheugen in. Teksten en concepten staan in de database.
export const NAMEN = { start: _t('Nieuw tabblad'), werkbank: _t('Botwijzigingen'), vandalisme: _t('Vandalisme'), links: _t('Linkonderhoud'), pagina: _t('Pagina'), artikel: _t('Nieuw artikel'), vertaling: _t('Vertaling'), wikidata: _t('Wikidata'), beoordeling: _t('Artikelen beoordelen'), zinnen: _t('Verouderde zinnen'), logboek: _t('Logboek'), instellingen: _t('Instellingen') };
const UNIEK = ['vandalisme', 'zinnen', 'instellingen', 'links', 'logboek', 'wikidata', 'beoordeling'];
const dicht = [];
let teller = 1;
export const tabs = $state({ lijst: [], actief: 0, klaar: false });
export const actief = () => tabs.lijst.find((t) => t.id === tabs.actief);
/** De wiki van het zichtbare tabblad; leeg is de standaardwiki. */
export const nuWiki = () => actief()?.wiki ?? '';
/** "en" voor en.wikipedia.org; andere wiki's voluit. */
export const kort = (host) => host.replace(/\.wikipedia\.org$/, '').replace(/\.org$/, '');
const EEN = ['instellingen', 'logboek', 'artikel', 'vertaling', 'wikidata', 'zinnen', 'beoordeling'];

const maak = (soort, s = {}, naam = NAMEN[soort], wiki = '') => ({ id: teller++, soort, naam, s, wiki: EEN.includes(soort) ? '' : wiki });
export function kies(id) { if (id !== tabs.actief) { tabs.actief = id; zeg(''); } }
/** Opent een scherm op de wiki van dit tabblad. Een nieuw tabblad begint altijd op de standaardwiki. */
export function open(soort, s = {}, naam = NAMEN[soort], wiki = soort === 'start' ? '' : nuWiki()) {
  if (EEN.includes(soort)) wiki = '';
  const er = tabs.lijst.find((t) => t.soort === soort && t.wiki === wiki && (UNIEK.includes(soort) || (soort === 'start') || (['pagina', 'vertaling', 'artikel'].includes(soort) && s?.id && t.s.id === s.id)));
  if (er) {
    const nu = actief();
    // Nieuwe werkpunten vervangen de oude in een tabblad dat al openstond.
    if (s.punten) er.s = { ...er.s, punten: s.punten };
    if (s.hulp) er.s.hulp = s.hulp;
    kies(er.id);
    if (nu?.soort === 'start' && nu.id !== er.id) tabs.lijst = tabs.lijst.filter((t) => t.id !== nu.id);
    return;
  }
  const t = maak(soort, s, naam, wiki);
  const n = tabs.lijst.findIndex((x) => x.id === tabs.actief);
  if (n >= 0 && tabs.lijst[n].soort === 'start') tabs.lijst[n] = t;
  else tabs.lijst.splice(n + 1, 0, t);
  tabs.actief = t.id; zeg('');
}
/** Staat deze pagina of vertaling al open in een ander tabblad? Ga er dan naartoe en sluit dit. */
export function staatOpen(id, dit) {
  const soort = tabs.lijst.find((t) => t.id === dit)?.soort;
  const er = tabs.lijst.find((t) => t.soort === soort && t.s.id === id && t.id !== dit);
  if (er) { kies(er.id); sluit(dit); }
  return !!er;
}
export function sluit(id) {
  const n = tabs.lijst.findIndex((t) => t.id === id);
  if (n < 0) return;
  const was = id === tabs.actief;
  const [weg] = tabs.lijst.splice(n, 1);
  if (weg.soort !== 'start') { dicht.push({ soort: weg.soort, naam: weg.naam, wiki: weg.wiki, s: $state.snapshot(weg.s) }); if (dicht.length > 10) dicht.shift(); }
  if (!tabs.lijst.length) tabs.lijst.push(maak('start'));
  if (was) kies(tabs.lijst[Math.min(n, tabs.lijst.length - 1)].id);
}
export function heropen() { const t = dicht.pop(); if (t) open(t.soort, t.s, t.naam, t.wiki); }
export function schuif(d) {
  const n = tabs.lijst.findIndex((t) => t.id === tabs.actief);
  kies(tabs.lijst[(n + d + tabs.lijst.length) % tabs.lijst.length].id);
}
/** Bij het opstarten: het startscherm vooraan, met de tabbladen van vorige keer erachter. */
export async function laadTabs() {
  let oud = [];
  try { oud = JSON.parse((await invoke('tabs')) ?? '[]'); } catch { /* onleesbaar: leeg beginnen */ }
  tabs.lijst = [maak('start'), ...oud.filter((t) => NAMEN[t.soort] && t.soort !== 'start').map((t) => maak(t.soort, t.s ?? {}, t.naam, t.wiki))];
  tabs.actief = tabs.lijst[0].id; tabs.klaar = true;
}
/** De lijst met recente wijzigingen is morgen verouderd en gaat niet mee. */
export const beeld = () => JSON.stringify(tabs.lijst.filter((t) => t.soort !== 'start').map(({ soort, naam, s, wiki }) => ({ soort, wiki: wiki || undefined, naam: naam === NAMEN[soort] ? undefined : naam, s: soort === 'vandalisme' ? {} : { ...s, start: undefined, nieuw: undefined } })));
