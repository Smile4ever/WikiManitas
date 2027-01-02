import { tick } from 'svelte';
import { invoke } from '@tauri-apps/api/core';
import { say } from './shared.svelte.js';
import { t as _t } from './i18n.js';
import { hostOf } from './wiki.js';
import * as visits from './visits.js';
/** @typedef {keyof typeof NAMES} Kind which screen a tab shows */
/**
 * A tab is a place: kind, name and a few values. Only the active tab exists as a screen;
 * the others take next to no memory. Texts and drafts are in the database.
 * @typedef {object} Tab
 * @property {number} id
 * @property {Kind} kind
 * @property {string} name
 * @property {Record<string, any>} s the values of the screen, such as `id`, `title` or `task`; each screen has its own
 * @property {string} wiki the host of its wiki; empty is the home wiki
 * @property {boolean} arriving it is still opening its page
 * @property {number} [from] the tab it was opened from
 */
/**
 * A closed tab, which can come back.
 * @typedef {{ kind: Kind, name: string, wiki: string, s: Record<string, any>, session: string, at: number }} ClosedTab
 */
/**
 * A tab that the user keeps. `name` is only there when it differs from that of the screen; `key` says which place it is.
 * @typedef {{ kind: Kind, host: string, name?: string, s: Record<string, any>, key: string }} Favourite
 */
export const NAMES = {
  start: _t('Home'),
  workbench: _t('Tasks'),
  vandalism: _t('Vandalism'),
  links: _t('Link maintenance'),
  page: _t('Page'),
  article: _t('New article'),
  translation: _t('Translation'),
  wikidata: _t('Wikidata'),
  versions: _t('Software versions'),
  item: _t('Item'),
  assessment: _t('Assess articles'),
  sentences: _t('Outdated sentences'),
  watchlist: _t('Watchlist'),
  talk: _t('Talk page'),
  five: _t('Five small things'),
  log: _t('Log'),
  figures: _t('Edits per week'),
  trash: _t('Trash'),
  news: _t('What is new?'),
  iabot: 'IABot',
  extension: _t('Extension'),
  chat: _t('AI chat'),
  settings: _t('Settings'),
};
/** @type {Kind[]} */
const UNIQUE = [
  'vandalism',
  'sentences',
  'settings',
  'links',
  'log',
  'figures',
  'trash',
  'news',
  'wikidata',
  'assessment',
  'watchlist',
  'iabot',
  'five',
  'versions',
];
/** The core has one task of its own, with an English name. */
export const taskName = (name) => (name === 'Software versions' ? NAMES.versions : name);
/** @type {ClosedTab[]} */
const close = [];
let counter = 1;
/** @type {{ list: Tab[], favourites: Favourite[], active: number, ready: boolean, round: number }} */
export const tabs = $state({ list: [], favourites: [], active: 0, ready: false, round: 0 });
/** The start screen is always the first tab. It cannot be closed or moved. */
const home = () => tabs.list[0];
export const active = () => tabs.list.find((t) => t.id === tabs.active);
/** The wiki of the visible tab; empty is the home wiki. */
export const tabWiki = () => active()?.wiki ?? '';
/** "en" for en.wikipedia.org; other wikis in full. */
export const short = (host) => host.replace(/\.wikipedia\.org$/, '').replace(/\.org$/, '');
/** @type {Kind[]} */
const HOME_ONLY = ['settings', 'log', 'figures', 'trash', 'news', 'iabot', 'extension'];

/** @type {(kind: Kind, s?: Record<string, any>, name?: string, wiki?: string) => Tab} */
const make = (kind, s = {}, name = NAMES[kind], wiki = '') => ({
  id: counter++,
  kind,
  name,
  s,
  wiki: HOME_ONLY.includes(kind) ? '' : wiki,
  arriving: !!s.title && !s.id,
});
/** Another default wiki was chosen: every tab stays on the wiki it was on. */
export function homeMoved(was, now) {
  for (const t of tabs.list)
    if (t.kind !== 'start' && !HOME_ONLY.includes(t.kind)) t.wiki = t.wiki === '' ? was : t.wiki === now ? '' : t.wiki;
}
export function choose(id) {
  if (id !== tabs.active) {
    tabs.active = id;
    say('');
  }
}
/** What you choose on the start screen opens on the wiki you chose there. After that it is on the home wiki again. */
function leaveHome() {
  if (tabs.active === home().id) home().wiki = '';
}
/**
 * Opens a screen on the wiki of this tab.
 * @param {Kind} kind
 * @param {Record<string, any>} [s]
 * @param {string} [name]
 * @param {string} [wiki]
 */
export function open(kind, s = {}, name = NAMES[kind], wiki = tabWiki()) {
  if (kind === 'start') {
    choose(home().id);
    return;
  }
  if (HOME_ONLY.includes(kind)) wiki = '';
  let er = tabs.list.find(
    (t) =>
      t.kind === kind &&
      t.wiki === wiki &&
      (UNIQUE.includes(kind) ||
        (kind === 'workbench' && s?.task && t.s.task === s.task) ||
        (kind === 'chat' && s?.chat && t.s.chat === s.chat) ||
        (kind === 'talk' && s?.title && t.s.title === s.title) ||
        (['page', 'translation', 'article', 'item'].includes(kind) && s?.id && t.s.id === s.id)),
  );
  // A second empty tab of the same kind has no use.
  if (!er && !Object.keys(s).length)
    er = tabs.list.find((t) => t.kind === kind && t.wiki === wiki && !t.s.id && !t.s.task && !t.s.title);
  if (er) {
    // New points replace the old ones in a tab that was already open.
    if (s.points) er.s = { ...er.s, points: s.points };
    if (s.help) er.s.help = s.help;
    if (s.undo) er.s.undo = s.undo;
    // The step you asked for, not the one you left. What you did not save yet stays.
    if (s.step && er.id !== tabs.active)
      er.s = {
        ...er.s,
        step: s.step,
        ...(s.step === 'reviewing' && !er.s.shown?.includes('ready') && { shown: ['ready'], chosen: null }),
      };
    leaveHome();
    if (er.id !== tabs.active) er.from = tabs.active;
    choose(er.id);
    return;
  }
  put(make(kind, s, name, wiki));
}
/**
 * Opens a tab for an extension, perhaps behind the others and at a place in the row.
 * @param {Kind} kind
 * @param {Record<string, any>} s
 * @param {string} [name]
 * @param {string} [wiki]
 * @param {{ active?: boolean, index?: number }} [options]
 */
export function add(kind, s, name, wiki, { active = true, index } = {}) {
  const t = make(kind, s, name, wiki),
    from = tabs.active;
  put(t);
  if (index > 0) move(t.id, Math.min(index, tabs.list.length - 1));
  if (!active) tabs.active = from;
  return tabs.list.find((x) => x.id === t.id);
}
/** Goes on with a conversation with the AI from the list: about a page in the editor, or in a tab of its own. */
export function openChat(x, wiki) {
  if (x.page) open('page', { title: x.name }, x.name, wiki);
  else open('chat', { chat: x.name, ...(x.about && { about: JSON.parse(x.about) }) }, x.title, wiki);
}
/**
 * Next to the active tab, or at the end when that is the start screen.
 * @param {Tab} t
 */
function put(t) {
  const n = tabs.list.findIndex((x) => x.id === tabs.active);
  tabs.list.splice(n > 0 ? n + 1 : tabs.list.length, 0, t);
  leaveHome();
  t.from = tabs.active;
  tabs.active = t.id;
  say('');
}
/** Is this page or translation already open in another tab? Then go there and close this one. */
export function alreadyOpen(id, own) {
  const { kind, from } = tabs.list.find((t) => t.id === own) ?? {};
  const er = tabs.list.find((t) => t.kind === kind && t.s.id === id && t.id !== own);
  if (er) {
    if (from !== er.id) er.from = from;
    choose(er.id);
    closetab(own);
  }
  return !!er;
}
/** Closes a tab. You go back to the tab it was opened from, or to the one on its left if that is gone. */
export function closetab(id) {
  const n = tabs.list.findIndex((t) => t.id === id);
  if (n < 1) return;
  const was = id === tabs.active;
  const [dropped] = tabs.list.splice(n, 1);
  went = visits.forget(went, id);
  close.push({
    kind: dropped.kind,
    name: dropped.name,
    wiki: dropped.wiki,
    s: $state.snapshot(dropped.s),
    session: `${id}`,
    at: Date.now(),
  });
  if (close.length > 10) close.shift();
  // What was opened from this tab goes back to where this tab came from.
  for (const t of tabs.list) if (t.from === id) t.from = dropped.from === t.id ? undefined : dropped.from;
  if (was) choose((tabs.list.find((t) => t.id === dropped.from) ?? tabs.list[n - 1]).id);
}
export function closeOthers(id) {
  choose(id);
  for (const t of tabs.list.filter((t) => t.id !== id)) closetab(t.id);
}
/** Puts a tab at another place in the row. */
export function move(id, to) {
  const n = tabs.list.findIndex((t) => t.id === id);
  if (n < 1 || to < 1 || to >= tabs.list.length || to === n) return;
  const [t] = tabs.list.splice(n, 1);
  tabs.list.splice(to, 0, t);
}
export const canReopen = () => close.length > 0;
/** Always a tab of its own: a duplicate can hold another list than the tab that stayed open. */
export function reopen(session) {
  const n = typeof session === 'string' ? close.findIndex((t) => t.session === session) : close.length - 1,
    t = n < 0 ? undefined : close.splice(n, 1)[0];
  if (t) put(make(t.kind, t.s, t.name, t.wiki));
  return !!t;
}
/** The closed tabs that can come back, the last one first. */
export const closedTabs = () => [...close].reverse();
/** A second tab on the same place. A page or article stays one and the same draft. A task has one tab, so a second one shows the list of tasks. */
export function duplicate(id) {
  const n = tabs.list.findIndex((t) => t.id === id);
  if (n < 1) return;
  const { kind, s, name, wiki } = tabs.list[n];
  const task = kind === 'workbench' && s.task;
  const t = make(kind, task ? {} : $state.snapshot(s), task ? NAMES[kind] : name, wiki);
  t.from = id;
  tabs.list.splice(n + 1, 0, t);
  choose(t.id);
}
/**
 * The place of a tab as a favourite. The wiki is written in full, so that it stays the same with another default wiki.
 * @param {Pick<Tab, 'kind' | 'name' | 's' | 'wiki'>} tab
 * @returns {Favourite}
 */
function favouriteOf({ kind, name, s = {}, wiki }) {
  // A page goes by its title: the draft it has now is gone once it is published.
  const own =
    kind === 'page' || kind === 'talk'
      ? { title: s.id ? name : s.title }
      : kind === 'chat'
        ? name === NAMES.chat
          ? {}
          : { chat: s.chat, about: s.about }
        : { id: s.id, task: s.task, path: s.path };
  const host = HOME_ONLY.includes(kind) ? '' : hostOf(wiki);
  const f = JSON.parse(JSON.stringify({ kind, host, name: name === NAMES[kind] ? undefined : name, s: own }));
  return {
    ...f,
    key: [kind, host, f.s.title ?? (f.s.path ? `${f.s.id} ${f.s.path}` : f.s.id) ?? f.s.task ?? f.s.chat ?? ''].join(
      ' ',
    ),
  };
}
const keep = () =>
  invoke('favourites_save', { favourites: JSON.stringify(tabs.favourites) }).catch((e) => say(e, true));
/** The start screen is always in view, so it has no use as a favourite. */
export const canFavour = (t) => !!t && t.kind !== 'start';
export const isFavourite = (t) => {
  const { key } = favouriteOf(t);
  return tabs.favourites.some((f) => f.key === key);
};
export function favour(t) {
  if (canFavour(t) && !isFavourite(t)) {
    tabs.favourites.push(favouriteOf(t));
    keep();
  }
}
export function unfavour(key) {
  tabs.favourites = tabs.favourites.filter((f) => f.key !== key);
  keep();
}
export function toggleFavourite(id) {
  const t = tabs.list.find((x) => x.id === id);
  if (isFavourite(t)) unfavour(favouriteOf(t).key);
  else favour(t);
}
/** Goes to the tab if it is open, and otherwise opens it. */
export function openFavourite(f) {
  const there = tabs.list.find((t) => canFavour(t) && favouriteOf(t).key === f.key);
  if (there) choose(there.id);
  else open(f.kind, $state.snapshot(f.s), f.name ?? NAMES[f.kind], f.host === hostOf('') ? '' : f.host);
}
// Back and forward go through the places you saw: tabs, and in one tab the pages, articles and steps of a task.
let went = $state.raw(visits.start());
/** @type {Kind[]} */
const OPENS = ['page', 'article', 'translation', 'item'];
const inTab = ({ kind, s }) =>
  OPENS.includes(kind)
    ? s.id
      ? { id: s.id }
      : {}
    : kind === 'workbench' && s.task
      ? { task: s.task, step: s.step }
      : {};
/** Remembers where you are now. */
export function visited() {
  const t = active();
  if (!t) return;
  const s = inTab(t);
  went = visits.visit(went, { tab: t.id, place: JSON.stringify(s), s }, t.arriving);
  if (s.id) t.arriving = false;
}
export const canGo = (step) => !!visits.next(went, step);
/** One step back (-1) or forward (1). */
export function go(step) {
  const to = visits.next(went, step),
    t = to && tabs.list.find((x) => x.id === to.tab);
  if (!t) return;
  went = { ...went, at: went.at + step };
  const other = JSON.stringify(inTab(t)) !== to.place;
  // Another step of the same task keeps what you did not save yet.
  if (other) {
    t.s = to.s.task && to.s.task === t.s.task ? { ...t.s, ...to.s } : { ...to.s };
    t.arriving = false;
    if (!to.s.id && !to.s.task) t.name = NAMES[t.kind];
  }
  choose(t.id);
  if (other) tabs.round++;
}
let refreshing = 0;
/** Loads the screen of a tab again. Only the visible tab is loaded, so this goes to that tab. */
export function refresh(id) {
  refreshing = id;
  choose(id);
  tabs.round++;
}
/** A page moved: its tabs go along, and the visible one loads it again. */
export function retitled(wiki, from, to) {
  const host = hostOf(wiki);
  for (const t of tabs.list)
    if (t.kind === 'page' && t.name === from && hostOf(t.wiki) === host) {
      t.name = to;
      if (t.s.title === from) t.s.title = to;
      if (t.id === tabs.active) refresh(t.id);
    }
}
/** For screens that also fetch something from the wiki then: true once after a refresh. */
export function refreshed(id) {
  const r = refreshing === id;
  if (r) refreshing = 0;
  return r;
}
export function shift(d) {
  const n = tabs.list.findIndex((t) => t.id === tabs.active);
  choose(tabs.list[(n + d + tabs.list.length) % tabs.list.length].id);
}
/** At startup: the start screen and the tabs of last time, on the one that was open. */
export async function loadTabs() {
  let old = [];
  try {
    old = JSON.parse((await invoke('tabs')) ?? '[]');
  } catch {
    /* unreadable: start empty */
  }
  // Before 0.23, the tasks that start by themselves had a screen of their own.
  const now = (t) => (t.kind === 'schedule' ? { ...t, kind: 'workbench', name: undefined, s: {} } : t);
  const once = (f) => (f.kind === 'schedule' ? { ...now(f), host: '', key: `workbench ${hostOf('')} ` } : f);
  try {
    tabs.favourites = JSON.parse((await invoke('favourites')) ?? '[]')
      .map(once)
      .filter((f, n, all) => all.findIndex((x) => x.key === f.key) === n)
      .filter((f) => NAMES[f.kind]);
  } catch {
    /* unreadable: start empty */
  }
  old = old.map(now).filter((t) => NAMES[t.kind] && t.kind !== 'start');
  const list = [make('start'), ...old.map((t) => make(t.kind, t.s ?? {}, t.name, t.wiki))];
  tabs.list = list;
  tabs.active = list[old.findIndex((t) => t.active) + 1].id;
  tabs.ready = true;
}
/** The list of recent changes is outdated tomorrow and is not kept. */
const kept = ({ kind, name, s, wiki }, active) => ({
  kind,
  active: active || undefined,
  wiki: wiki || undefined,
  name: name === NAMES[kind] ? undefined : name,
  s: kind === 'vandalism' ? {} : { ...s, start: undefined, updated: undefined },
});
export const snapshot = () =>
  JSON.stringify(tabs.list.filter((t) => t.kind !== 'start').map((t) => kept(t, t.id === tabs.active)));

// More windows. Each has tabs of its own, but a page, task or conversation is open in only one of them: two editors would overwrite each other's draft.
/**
 * What a tab has open, as every window calls it. The first one says it best.
 * @param {Pick<Tab, 'kind' | 'name' | 's' | 'wiki'>} tab
 * @returns {string[]}
 */
export function keysOf({ kind, name, s, wiki }) {
  if (kind === 'settings' || kind === 'iabot') return [kind];
  if (kind === 'workbench') return s.task ? [`${kind} ${s.task}`] : [];
  if (kind === 'chat') return s.chat ? [`${kind} ${s.chat}`] : [];
  if (!OPENS.includes(kind)) return [];
  const title = kind === 'page' && (s.id ? name : s.title);
  return [s.id && `${kind} ${s.id}`, title && `title ${hostOf(wiki)} ${title}`].filter(Boolean);
}
/** Goes to the tab that another window asked for. */
export function showKey(key) {
  const t = tabs.list.find((x) => keysOf(x).includes(key));
  if (t) choose(t.id);
}
/** Is what this tab has open already in another window? Then that window comes in front, and this tab goes away. */
export async function onlyHere(id, key) {
  if (await invoke('window_find', { key }).catch(() => false)) closetab(id);
}
/** Another window, with this tab or with only the start screen. */
export const newWindow = (t) =>
  invoke('window_open', { tabs: JSON.stringify(t ? [kept(t, true)] : []) }).catch((e) => {
    say(e, true);
    return false;
  });
/** The website of IABot and the page of an extension belong to the window they are in. */
export const canMoveOut = (t) => !!t && !['start', 'iabot', 'extension'].includes(t.kind);
/** Moves a tab to a window of its own. */
export async function moveOut(id) {
  const t = $state.snapshot(tabs.list.find((x) => x.id === id));
  closetab(id);
  const gone = close.at(-1);
  // First the screen goes, which saves what you typed, and the core hears that the page is no longer open here.
  await tick();
  if ((await newWindow(t)) === false) reopen(gone.session);
  else if (close.includes(gone)) close.splice(close.indexOf(gone), 1);
}
/** Opens a page of the wiki in another window. If it is open already, its tab moves there or its window comes in front. */
export async function openInWindow(title, wiki) {
  const t = make('page', { title }, title, wiki),
    [key] = keysOf(t);
  const here = tabs.list.find((x) => keysOf(x).includes(key));
  if (here) await moveOut(here.id);
  else if (!(await invoke('window_find', { key }).catch(() => false))) await newWindow(t);
}
