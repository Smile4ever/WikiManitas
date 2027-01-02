// Opening, changing and closing tabs for an extension, here or in your browser.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { tell } from './webext-frames.js';
import { SCREEN, needs, onPages, pageAddress } from './webext-where.js';
import { pageIn } from './webext-scripts.js';
import {
  add,
  choose,
  closedTabs,
  closetab,
  duplicate,
  move,
  open as openScreen,
  refresh,
  reopen,
  tabs,
} from './tabs.svelte.js';
import { closedSeen, inWindow, seen, tabOf, target, theWindow } from './webext-tabs.js';
import { setSidebar, showPage, shown } from './webext-panels.svelte.js';
import { previewTarget, wikiOrigin } from './preview.js';
import { isSite, jarFor } from './webext-network.js';
import { PHONE } from './phone.js';
import { call, say } from './shared.svelte.js';
import { fits, globs } from './pattern.js';

// A window of your browser: the app has only one of its own.
const BROWSER = 2;
// What an extension opened in your browser: id -> { x, url }. The app does not see those tabs, but an extension may want to use one again.
const away = new Map();
let lastAway = 1e9;
const awaySeen = (id) => ({
  id,
  index: -1,
  windowId: BROWSER,
  active: false,
  highlighted: false,
  pinned: false,
  incognito: false,
  status: 'complete',
  url: away.get(id).url,
});
const isAway = (x, id) => away.get(id)?.x === x.id;
/** The window of an extension in which you log in at a website, as a tab: extension -> id in `away`. */
export const siteTabs = new Map();
/** Which page of the extension came in the place of that window: an extension can ask for it more than once. */
const became = new Map();
const goneAway = (x, id) => {
  if (away.delete(id)) tell(x, 'tabs.onRemoved', [id, { windowId: BROWSER, isWindowClosing: true }]);
};
async function openSite(x, url) {
  await invoke('extension_site', { id: x.id, url });
  let id = siteTabs.get(x.id);
  if (!away.has(id)) {
    id = ++lastAway;
    siteTabs.set(x.id, id);
  }
  away.set(id, { x: x.id, url });
  return { ...awaySeen(id), active: true };
}
listen('extension-site', ({ payload: { id, url } }) => {
  const x = onPages().find((y) => y.id === id),
    tab = siteTabs.get(id);
  if (!x || !away.has(tab)) return;
  if (!url) {
    siteTabs.delete(id);
    goneAway(x, tab);
    return;
  }
  away.get(tab).url = url;
  tell(x, 'tabs.onUpdated', [tab, { url, status: 'complete' }, { ...awaySeen(tab), active: true }]);
}).catch((e) => console.error(e));
/** A picture of the page in the active tab. Only that page: what else is in the window is not for an extension. */
async function picture(x, id, { format = 'png', quality = 92 } = {}) {
  const [, f] = pageIn(x, id),
    r = f.element.getBoundingClientRect();
  if (id !== tabs.active || r.width < 1 || r.height < 1) throw new Error('This page is not in view');
  const all = new Image();
  all.src = await invoke('extension_capture');
  await all.decode();
  const k = all.width / innerWidth,
    c = document.createElement('canvas'),
    top = Math.max(0, r.top),
    left = Math.max(0, r.left);
  c.width = Math.round((Math.min(r.right, innerWidth) - left) * k);
  c.height = Math.round((Math.min(r.bottom, innerHeight) - top) * k);
  c.getContext('2d').drawImage(all, -left * k, -top * k);
  return c.toDataURL(format === 'jpeg' ? 'image/jpeg' : 'image/png', quality / 100);
}
/** Opens a page of the wiki of this tab here, and anything else in the browser. */
async function openTab(
  /** @type {{ url?: string, active?: boolean, index?: number, windowId?: number, openerTabId?: number }} */ {
    url,
    active = true,
    index,
    windowId,
    openerTabId,
  },
  from,
  x,
) {
  // The button for a new tab opens the start screen, as it does in the app itself.
  if (!url || /^about:(newtab|home|blank)$/.test(url) || tabs.list.some((t) => url === `about:${t.kind}`)) {
    if (active) openScreen('start');
    return seen(x, tabs.list[0]);
  }
  if (String(url).startsWith(pageAddress(x)))
    return seen(x, showPage(x, String(url).slice(pageAddress(x).length), { fresh: true, active, index }));
  // The address that a screen of the app has for extensions. It is on no wiki, so a website could only say that it is not there.
  if (String(url).replace(/%3A/gi, ':').replace(/%2F/gi, '/').includes(SCREEN))
    await missing('This is a screen of WikiManitas, not a page on the web.')();
  const wiki = (tabs.list.find((t) => t.id === (openerTabId ?? from)) ?? tabs.list[0]).wiki;
  const to = previewTarget(String(url), wikiOrigin(wiki));
  if (!to?.title && !to?.url) throw new Error('This address cannot be opened');
  const site = to.url && URL.canParse(to.url) ? new URL(to.url) : null;
  if (site?.protocol === 'https:' && jarFor(x, site) && isSite(x, site) && !PHONE) return openSite(x, site.href);
  if (to.url || windowId === BROWSER) {
    await (to.url ? call('open_web', { url: to.url }) : call('open_wiki', { wiki, title: to.title, view: true }));
    const id = ++lastAway;
    away.set(id, { x: x.id, url: String(url) });
    return awaySeen(id);
  }
  return seen(x, add('page', { title: to.title }, to.title, wiki, { active, index }));
}
export const missing = (text) => async () => {
  say(text, true);
  throw new Error(text);
};
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const openApi = {
  'tabs.query': async (x, [q]) => {
    const { active, highlighted = active, url, title, index, windowId, pinned } = q ?? {},
      same = (a, b) => (a ?? null) === null || a === b;
    if (!inWindow(windowId ?? undefined)) return [];
    return tabs.list
      .map((t) => seen(x, t))
      .filter(
        (t) =>
          same(active, t.active) &&
          same(highlighted, t.active) &&
          same(index, t.index) &&
          same(pinned, t.pinned) &&
          ((url ?? null) === null || (!!t.url && [].concat(url).some((p) => fits(p, t.url)))) &&
          ((title ?? null) === null || (t.title !== undefined && globs(title, t.title))),
      );
  },
  'tabs.get': async (x, [id]) => (isAway(x, id) ? awaySeen(id) : seen(x, tabOf(id))),
  'tabs.detectLanguage': async (x, [id]) => {
    const [, f] = pageIn(x, id ?? tabs.active);
    return new URL(f.url).hostname.split('.')[0];
  },
  'tabs.getCurrent': async (x, _, f) =>
    seen(
      x,
      tabs.list.find((t) => t.id === f.tab),
    ),
  // The page of a tab stays the same here, because its text may have changes. Another address gets a tab of its own.
  'tabs.update': async (x, args, f) => {
    if (became.has(args[0]) && tabs.list.some((t) => t.id === became.get(args[0])))
      args = [became.get(args[0]), args[1]];
    // In your browser that becomes a new tab.
    if (isAway(x, args[0])) {
      const { url } = args[1] ?? {},
        id = args[0];
      // After logging in, an extension can go on with a page of its own.
      if (String(url).startsWith(pageAddress(x))) {
        const t = await openTab({ url }, undefined, x);
        if (siteTabs.get(x.id) === id) {
          became.set(id, t.id);
          await invoke('extension_site_close', { id: x.id });
        }
        return t;
      }
      if (url && siteTabs.get(x.id) === id && isSite(x, new URL(url))) return openSite(x, String(url));
      if (url) {
        await call('open_web', { url: String(url) });
        away.get(args[0]).url = String(url);
      }
      return awaySeen(args[0]);
    }
    const [t, props = {}] = target(args, f),
      own = String(props.url).startsWith(pageAddress(x));
    if (own && t.kind === 'extension' && t.s.id === x.id) {
      t.s.path = String(props.url).slice(pageAddress(x).length);
      if (props.active || t.id === tabs.active) refresh(t.id);
      return seen(x, t);
    }
    if (props.url) return openTab({ url: props.url, openerTabId: t.id }, f.tab, x);
    if (props.active || props.highlighted) choose(t.id);
    return seen(x, t);
  },
  'tabs.move': async (x, [ids, { index } = {}]) => {
    const all = [].concat(ids).map(tabOf);
    all.forEach((t, n) => move(t.id, index < 0 ? tabs.list.length - 1 : Math.max(1, index + n)));
    return Array.isArray(ids) ? all.map((t) => seen(x, t)) : seen(x, all[0]);
  },
  'tabs.duplicate': async (x, [id]) => {
    duplicate(tabOf(id).id);
    return seen(
      x,
      tabs.list.find((t) => t.id === tabs.active),
    );
  },
  'tabs.reload': async (x, args, f) => {
    refresh(target(args, f)[0].id);
  },
  'tabs.remove': async (x, [ids]) => {
    for (const id of [].concat(ids)) {
      if (siteTabs.get(x.id) === id) await invoke('extension_site_close', { id: x.id });
      else if (isAway(x, id)) goneAway(x, id);
      else closetab(id);
    }
  },
  'tabs.captureVisibleTab': (x, args) => picture(x, tabs.active, args.find((a) => typeof a === 'object' && a) ?? {}),
  'tabs.captureTab': (x, args, f) => {
    const [t, how] = target(args, f);
    return picture(x, t.id, how);
  },
  'search.search': async (x, [{ query = '' } = {}]) => {
    needs(x, 'search');
    const u = new URL(
      `${wikiOrigin(tabs.list.find((t) => t.id === tabs.active)?.wiki ?? '')}/w/index.php?title=Special:Search`,
    );
    u.searchParams.set('search', String(query));
    await call('open_web', { url: u.href });
  },
  'search.query': (x, [{ text } = {}]) => openApi['search.search'](x, [{ query: text }]),
  'sessions.getRecentlyClosed': async (x, [{ maxResults = 25 } = {}]) => {
    needs(x, 'sessions');
    return closedTabs()
      .slice(0, maxResults)
      .map((t) => closedSeen(x, t));
  },
  'sessions.restore': async (x, [session]) => {
    needs(x, 'sessions');
    if (!reopen(session)) throw new Error(`Could not restore object using sessionId ${session}.`);
    return {
      lastModified: Date.now(),
      tab: seen(
        x,
        tabs.list.find((t) => t.id === tabs.active),
      ),
    };
  },
  'tabs.create': (x, [props = {}], f) => openTab(props, f.tab, x),
  'windows.get': async (x, [id, q]) => {
    if (!inWindow(id)) throw new Error(`No window with id: ${id}`);
    return theWindow(x, q);
  },
  'windows.getCurrent': async (x, [q]) => theWindow(x, q),
  'windows.getLastFocused': async (x, [q]) => theWindow(x, q),
  'windows.getAll': async (x, [q]) => [theWindow(x, q)],
  'windows.create': async (x, [{ url, tabId } = {}], f) => {
    if (tabId !== undefined) throw new Error('WikiManitas has one window');
    for (const u of [].concat(url ?? [])) await openTab({ url: u, windowId: BROWSER }, f.tab, x);
    return { id: BROWSER };
  },
  // A change on the watchlist is not a tab of its own.
  'window.close': async (x, _, f) => {
    if (f.view === 'dialog') shown.page = null;
    else if (f.view === 'sidebar') setSidebar(x, false);
    else if (f.view === 'tab') closetab(f.tab);
    else if (f.kind === 'content' && !f.act) closetab(f.tab);
  },
};
