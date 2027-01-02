// The tabs and the window of the app, as an extension sees them.
import { has, onPages, pageAddress, pageUrl } from './webext-where.js';
import logo from '../brand/logo.svg?raw';
import { hostOf } from './wiki.js';
import { tabs } from './tabs.svelte.js';
import { fits } from './pattern.js';

export const urlOf = (t, x) => {
  if (t.kind === 'page') return pageUrl(t.s.title ?? t.name, t.wiki);
  // Which page of an extension it is, is only for that extension.
  const own = t.kind === 'extension' && (!x || t.s.id === x.id) && onPages().find((y) => y.id === t.s.id);
  // As `about:preferences` in Firefox. An extension may show this to the user.
  return own ? pageAddress(own, t.s.path) : `about:${t.kind}`;
};
const LOGO = `data:image/svg+xml,${encodeURIComponent(logo)}`;
/** The picture of a tab: that of its extension or its wiki, and for the rest of the app its logo. */
export const tabIcon = (t) => {
  const own = t.kind === 'extension' && onPages().find((y) => y.id === t.s.id)?.page;
  if (own) return own.action?.icon || own.sidebar?.icon || LOGO;
  if (['start', 'settings', 'log', 'figures', 'trash', 'news', 'iabot', 'chat', 'extension'].includes(t.kind))
    return LOGO;
  return `https://${['item', 'wikidata', 'versions'].includes(t.kind) ? 'www.wikidata.org' : hostOf(t.wiki)}/favicon.ico`;
};
/** When you were last on a tab: id -> time. */
export const accessed = new Map();
/** A tab of the app as an extension sees it. All tabs are in one window. What is in it, only with the permission for that. */
export const seen = (x, t) => {
  if (!t) return undefined;
  const url = urlOf(t, x),
    on = t.id === tabs.active,
    open =
      (t.kind === 'extension' && t.s.id === x.id) ||
      has(x, 'tabs') ||
      (on && has(x, 'activeTab')) ||
      x.page.hosts.some((p) => fits(p, url));
  return {
    id: t.id,
    index: tabs.list.findIndex((y) => y.id === t.id),
    windowId: 1,
    active: on,
    highlighted: on,
    pinned: t.kind === 'start',
    incognito: false,
    discarded: false,
    hidden: false,
    audible: false,
    mutedInfo: { muted: false },
    attention: false,
    cookieStoreId: 'firefox-default',
    lastAccessed: on ? Date.now() : (accessed.get(t.id) ?? 0),
    status: 'complete',
    ...(t.from && { openerTabId: t.from }),
    ...(open && { title: t.name, url, favIconUrl: tabIcon(t) }),
  };
};
export const senderOf = (x, f) => ({
  id: x.id,
  url: f.url || f.element.src,
  ...(f.tab && {
    frameId: 0,
    tab: seen(
      x,
      tabs.list.find((t) => t.id === f.tab),
    ),
  }),
});
export const tabOf = (id) => {
  const t = tabs.list.find((y) => y.id === id);
  if (!t) throw new Error(`Invalid tab ID: ${id}`);
  return t;
};
/** The tab for a function where its number may be left out, and the rest: [tab, props]. */
export const target = (args, f) =>
  typeof args[0] === 'number' ? [tabOf(args[0]), args[1]] : [tabOf(f.tab ?? tabs.active), args[0] ?? args[1]];
export const inWindow = (id) => id === undefined || id === 1 || id === -2;
export const theWindow = (x, q) => ({
  id: 1,
  focused: document.hasFocus(),
  type: 'normal',
  state: 'normal',
  incognito: false,
  alwaysOnTop: false,
  ...(q?.populate && { tabs: tabs.list.map((t) => seen(x, t)) }),
});
export const closedSeen = (x, t) => ({
  lastModified: t.at,
  tab: {
    sessionId: t.session,
    id: -1,
    index: 0,
    windowId: 1,
    active: false,
    highlighted: false,
    pinned: false,
    incognito: false,
    ...(has(x, 'tabs') && { title: t.name, url: urlOf(t, x) }),
  },
});
