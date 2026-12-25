import { invoke } from '@tauri-apps/api/core';
import { say } from './shared.svelte.js';
import { t as _t } from './i18n.js';
// A tab is a place: kind, name and a few values. Only the active tab exists as a screen;
// the others take next to no memory. Texts and drafts are in the database.
export const NAMES = { start: _t('New tab'), workbench: _t('Bot edits'), vandalism: _t('Vandalism'), links: _t('Link maintenance'), page: _t('Page'), article: _t('New article'), translation: _t('Translation'), wikidata: _t('Wikidata'), item: _t('Item'), assessment: _t('Assess articles'), sentences: _t('Outdated sentences'), log: _t('Log'), chat: _t('AI chat'), settings: _t('Settings') };
const UNIQUE = ['vandalism', 'sentences', 'settings', 'links', 'log', 'wikidata', 'assessment'];
const close = [];
let counter = 1;
export const tabs = $state({ list: [], active: 0, ready: false, round: 0 });
export const active = () => tabs.list.find((t) => t.id === tabs.active);
/** The wiki of the visible tab; empty is the home wiki. */
export const tabWiki = () => active()?.wiki ?? '';
/** "en" for en.wikipedia.org; other wikis in full. */
export const short = (host) => host.replace(/\.wikipedia\.org$/, '').replace(/\.org$/, '');
const HOME_ONLY = ['settings', 'log'];

const make = (kind, s = {}, name = NAMES[kind], wiki = '') => ({ id: counter++, kind, name, s, wiki: HOME_ONLY.includes(kind) ? '' : wiki });
/** Another default wiki was chosen: every tab stays on the wiki it was on. */
export function homeMoved(was, now) {
  for (const t of tabs.list) if (!HOME_ONLY.includes(t.kind)) t.wiki = t.wiki === '' ? was : t.wiki === now ? '' : t.wiki;
}
export function choose(id) { if (id !== tabs.active) { tabs.active = id; say(''); } }
/** Opens a screen on the wiki of this tab. A new tab always starts on the home wiki. */
export function open(kind, s = {}, name = NAMES[kind], wiki = kind === 'start' ? '' : tabWiki()) {
  if (HOME_ONLY.includes(kind)) wiki = '';
  let er = tabs.list.find((t) => t.kind === kind && t.wiki === wiki && (UNIQUE.includes(kind) || (kind === 'start') || (kind === 'workbench' && s?.task && t.s.task === s.task) || (['page', 'translation', 'article', 'item'].includes(kind) && s?.id && t.s.id === s.id)));
  // A second empty tab of the same kind has no use.
  if (!er && !Object.keys(s).length) er = tabs.list.find((t) => t.kind === kind && t.wiki === wiki && !t.s.id && !t.s.task && !t.s.title);
  if (er) {
    const now = active();
    // New points replace the old ones in a tab that was already open.
    if (s.points) er.s = { ...er.s, points: s.points };
    if (s.help) er.s.help = s.help;
    if (s.undo) er.s.undo = s.undo;
    choose(er.id);
    if (now?.kind === 'start' && now.id !== er.id) tabs.list = tabs.list.filter((t) => t.id !== now.id);
    return;
  }
  put(make(kind, s, name, wiki));
}
/** Next to the active tab, or instead of it when that is the start screen. */
function put(t) {
  const n = tabs.list.findIndex((x) => x.id === tabs.active);
  if (n >= 0 && tabs.list[n].kind === 'start') tabs.list[n] = t;
  else tabs.list.splice(n + 1, 0, t);
  tabs.active = t.id; say('');
}
/** Is this page or translation already open in another tab? Then go there and close this one. */
export function alreadyOpen(id, own) {
  const kind = tabs.list.find((t) => t.id === own)?.kind;
  const er = tabs.list.find((t) => t.kind === kind && t.s.id === id && t.id !== own);
  if (er) { choose(er.id); closetab(own); }
  return !!er;
}
export function closetab(id) {
  const n = tabs.list.findIndex((t) => t.id === id);
  if (n < 0) return;
  const was = id === tabs.active;
  const [dropped] = tabs.list.splice(n, 1);
  if (dropped.kind !== 'start') { close.push({ kind: dropped.kind, name: dropped.name, wiki: dropped.wiki, s: $state.snapshot(dropped.s) }); if (close.length > 10) close.shift(); }
  if (!tabs.list.length) tabs.list.push(make('start'));
  if (was) choose(tabs.list[Math.min(n, tabs.list.length - 1)].id);
}
export function closeOthers(id) { choose(id); for (const t of tabs.list.filter((t) => t.id !== id)) closetab(t.id); }
/** Puts a tab at another place in the row. */
export function move(id, to) {
  const n = tabs.list.findIndex((t) => t.id === id);
  if (n < 0 || to < 0 || to >= tabs.list.length || to === n) return;
  const [t] = tabs.list.splice(n, 1);
  tabs.list.splice(to, 0, t);
}
export const canReopen = () => close.length > 0;
/** Always a tab of its own: a duplicate can hold another list than the tab that stayed open. */
export function reopen() { const t = close.pop(); if (t) put(make(t.kind, t.s, t.name, t.wiki)); }
/** A second tab on the same place. A page or article stays one and the same draft. A task has one tab, so a second one shows the list of tasks. */
export function duplicate(id) {
  const n = tabs.list.findIndex((t) => t.id === id);
  if (n < 0) return;
  const { kind, s, name, wiki } = tabs.list[n];
  const task = kind === 'workbench' && s.task;
  const t = make(kind, task ? {} : $state.snapshot(s), task ? NAMES[kind] : name, wiki);
  tabs.list.splice(n + 1, 0, t);
  choose(t.id);
}
let refreshing = 0;
/** Loads the screen of a tab again. Only the visible tab is loaded, so this goes to that tab. */
export function refresh(id) { refreshing = id; choose(id); tabs.round++; }
/** For screens that also fetch something from the wiki then: true once after a refresh. */
export function refreshed(id) { const r = refreshing === id; if (r) refreshing = 0; return r; }
export function shift(d) {
  const n = tabs.list.findIndex((t) => t.id === tabs.active);
  choose(tabs.list[(n + d + tabs.list.length) % tabs.list.length].id);
}
/** At startup: the start screen first, with the tabs of last time behind it. */
export async function loadTabs() {
  let old = [];
  try { old = JSON.parse((await invoke('tabs')) ?? '[]'); } catch { /* unreadable: start empty */ }
  tabs.list = [make('start'), ...old.filter((t) => NAMES[t.kind] && t.kind !== 'start').map((t) => make(t.kind, t.s ?? {}, t.name, t.wiki))];
  tabs.active = tabs.list[0].id; tabs.ready = true;
}
/** The list of recent changes is outdated tomorrow and is not kept. */
export const snapshot = () => JSON.stringify(tabs.list.filter((t) => t.kind !== 'start').map(({ kind, name, s, wiki }) => ({ kind, wiki: wiki || undefined, name: name === NAMES[kind] ? undefined : name, s: kind === 'vandalism' ? {} : { ...s, start: undefined, updated: undefined } })));
