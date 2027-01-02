import { untrack } from 'svelte';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import logo from '../brand/logo.svg?raw';
import { installed, WIKI_ACCOUNT } from './extensions.svelte.js';
import { fits, fitsSite, globs } from './pattern.js';
import { followTo, previewTarget, wikiOrigin } from './preview.js';
import { PHONE } from './phone.js';
import { FIRST } from './window.js';
import { call, say } from './shared.svelte.js';
import { pressed } from './shortcut.js';
import { templateLink } from './templatelink.js';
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
import { hostOf } from './wiki.js';
// Extensions for pages. Their scripts run in frames that cannot reach the app: see src-tauri/src/extensions/web.rs.
// Here is what they can ask for: see "Extensions for pages" in docs/writing-extensions.md.

/** Windows has no schemes of its own in its webview: there it is http://wmext.<host>/. */
const address = (host, path = '') =>
  (convertFileSrc('', 'wmext').startsWith('http') ? `http://wmext.${host}.localhost/` : `wmext://${host}.localhost/`) +
  path;
export const SHELL = address('page');
export const pageAddress = (x, path) => address(`x${x.page.slot}`, path);
/** The extensions for pages that are switched on. Only in the first window. */
export const onPages = () => installed.list.filter((x) => FIRST && x.on && !x.problem && x.page);
/** Does this extension work here? The places are in src-tauri/src/extensions/store.rs; only 'screens' is a choice. */
const worksIn = (x, place) => x.places.includes(place);
/** The wikis of Wikimedia. An extension can only read from them: see `request`. */
const WIKIS =
  /(^|\.)(wikipedia|wikimedia|wikidata|wiktionary|wikibooks|wikinews|wikiquote|wikisource|wikiversity|wikivoyage|wikifunctions|mediawiki)\.org$/;
/** Does it use no other websites than those? Then the text of a page stays here. */
export const onlyWikis = (x) =>
  x.page.net.every((p) => p !== '<all_urls>' && WIKIS.test(p.split('/')[2].replace(/^\*\./, '')));
/** Would it make a difference for this extension to work on other screens? A list of tabs, for example, is only a panel. */
export const forScreens = (x) =>
  x.page.content.length > 0 || ['contextMenus', 'scripting', 'userScripts'].some((p) => has(x, p));
/** Those with parts of their own, next to the scripts on a page. A user script is only that. */
export const withBackground = () => onPages().filter((x) => !x.page.userscript);
/** The page of an extension that is open over the app: { x, path }. With `popup` it belongs to the button, and `size` is what it asks for. */
export const shown = $state({ page: null });
export function showOptions(x) {
  if (x.page.in_tab && x.page.options) showPage(x, x.page.options);
  else if (x.page.options) shown.page = { x, path: x.page.options };
}
/** A page of an extension in a tab of the app. The same page has one tab, unless the extension itself asks for more. */
function showPage(x, path, { fresh = false, ...how } = {}) {
  if (shown.page?.popup) shown.page = null;
  const there =
    !fresh && tabs.list.find((t) => t.kind === 'extension' && t.s.id === x.id && t.s.path.split(/[?#]/)[0] === path);
  if (there) {
    choose(there.id);
    return there;
  }
  return add('extension', { id: x.id, path }, x.name, '', how);
}
/** The extension that has its panel open beside the page. A matter of this window only, so it stays with the window. */
export const sidebar = $state({ id: localStorage.getItem('sidebar') ?? '', set: {} });
const panels = () => onPages().filter((x) => x.page.sidebar);
function setSidebar(x, on) {
  sidebar.id = on ? x.id : '';
  localStorage.setItem('sidebar', sidebar.id);
}
const panelOf = (x) => ({ ...x.page.sidebar, ...sidebar.set[x.id] });
/** What is in the panel now: { x, title, popup }. */
export const openPanel = () => {
  const x = panels().find((y) => y.id === sidebar.id);
  return x ? { x, ...panelOf(x) } : null;
};
/** That panel is a list of the tabs, such as Tab Center Reborn. Another page that the extension puts in it may be something else. */
export const tabsInPanel = () => {
  const p = openPanel();
  return !!p?.x.page.lists_tabs && p.popup === p.x.page.sidebar.popup;
};

const chosen = (c, url) =>
  c.matches.some((p) => fits(p, url)) &&
  !c.exclude.some((p) => fits(p, url)) &&
  (!c.globs.length || c.globs.some((g) => globs(g, url))) &&
  !c.exclude_globs.some((g) => globs(g, url));
/** Can it do something on this page later: in the menu, or by putting a script in it? Manifest V2 has no permission for the last one. */
const visits = (x, url) =>
  !x.page.userscript &&
  (has(x, 'contextMenus') ||
    ((x.page.generation === 2 || has(x, 'scripting') || has(x, 'userScripts')) &&
      (has(x, 'activeTab') || x.page.hosts.some((p) => fits(p, url)))));
/** The scripts for a page: [{ x, scripts, css }]. Without a script, the extension only may come later. */
export const scriptsFor = (url, place = 'previews') =>
  onPages()
    .filter((x) => worksIn(x, place))
    .flatMap((x) => {
      // Each file by itself, as in a browser: a mistake in one does not stop the next, and a script can see which file it is in. An empty name only makes the world of the extension.
      // The files of a user script belong together.
      const own = (c, n) =>
        x.page.userscript
          ? [`x${x.page.slot}-${n}.js`]
          : (c.js.length ? c.js : ['']).map((f) => `x${x.page.slot}/${f.split('/').map(encodeURIComponent).join('/')}`);
      const all = x.page.content.flatMap((c, n) => (chosen(c, url) ? [{ x, scripts: own(c, n), css: c.css }] : []));
      return all.length || !visits(x, url) ? all : [{ x, scripts: [], css: [] }];
    });
export const pageUrl = (title, wiki) =>
  `${wikiOrigin(wiki)}/wiki/${encodeURIComponent(title.replace(/ /g, '_')).replace(/%(3A|2F)/g, decodeURIComponent)}`;

/** What extensions get as the address of a screen of the app that is not a page: an empty page of its wiki. */
export const SCREEN = 'Special:BlankPage/WikiManitas';
/** The scripts for the screens of the app. What only has items for the menu needs no frame for that. */
export const screenScripts = (url) =>
  scriptsFor(url, 'screens').filter((s) => s.scripts.length || has(s.x, 'scripting') || has(s.x, 'userScripts'));

/** The address of a change on the wiki. */
export const diffUrl = (title, rev, base, wiki) =>
  `${wikiOrigin(wiki)}/w/index.php?title=${encodeURIComponent(title.replace(/ /g, '_'))}&diff=${rev}&oldid=${base || 'prev'}`;
/** The page of a change as user scripts look for it: the same buttons as on the wiki. `data-act` says what the app does for it. */
export const diffPage = (title, url, can) => {
  const h = document.createElement('h1');
  h.id = 'firstHeading';
  h.textContent = title;
  return (
    `${h.outerHTML}${can.patrol ? '<div class="patrollink">[<a data-act="patrol" href="#">patrol</a>]</div>' : ''}${can.next ? `<a id="differences-nextlink" data-act="next" href="${url.replace(/&/g, '&amp;').replace(/diff=.*/, 'diff=next')}">next</a>` : ''}` +
    // On the wiki, the second one appears after the first and is the confirmation.
    (can.thank
      ? '<a class="mw-thanks-thank-link" href="#">thank</a> <a class="mw-thanks-thank-link" data-act="thank" href="#">yes</a>'
      : '')
  );
};

// The frames that may send messages: window -> { kind, xs, tab, url, element, ready, queue }. A frame speaks only for its own extensions.
// A page of an extension also has a view: 'dialog', 'tab', 'sidebar', or 'inside' when it is in a frame of another page.
// `live` has the extensions that have a script in a page. Only those can answer.
// The frame of a change also has act(what), and quiet() for when the app itself says what happens.
// The frame that stands for a screen of the app has scroll(how). It is never in view, and not a page in which an extension can do something later.
const frames = new Map();
// The backgrounds that are starting: what they ask waits until what is left of the last time is gone.
const starting = new Map();
const send = (w, m) => w.postMessage(m, '*');
/** Attach to a frame. kind: 'content', 'background' or 'options'; xs: the extensions in it. */
export const frame =
  (kind, xs, more = {}) =>
  (element) => {
    const w = element.contentWindow;
    frames.set(w, {
      kind,
      xs,
      element,
      ready: false,
      queue: [],
      live: new Set(xs.map((x) => x.id)),
      menu: [],
      ...more,
    });
    if (kind === 'background') starting.set(w, begins(xs[0]));
    return () => {
      starting.delete(w);
      frames.delete(w);
      for (const [y, f] of [...frames]) if (f.host === w) frames.delete(y);
      for (const [id, a] of answers)
        if (a.to === w) {
          answers.delete(id);
          a.bad(GONE);
        }
      for (const [id, p] of [...ports]) leave(id, p, w);
      if (kind === 'background') for (const x of xs) stopAlarms(x.id);
    };
  };
/** A frame that a script of an extension made in a page, with a page of the extension itself. It can do no more than the frame it is in. */
function inside(w, slot) {
  const host = w && w.parent !== window ? frames.get(w.parent) : null,
    x = host?.xs.find((y) => y.page.slot === slot);
  if (!x || host.act || host.scroll) return undefined;
  const f = {
    kind: 'options',
    view: 'inside',
    xs: [x],
    host: w.parent,
    tab: host.tab,
    element: host.element,
    url: '',
    ready: false,
    queue: [],
    live: new Set([x.id]),
    menu: [],
  };
  frames.set(w, f);
  return f;
}
/** Does something as soon as the scripts of a frame are there. */
const later = (f, go) => {
  if (f.ready) go();
  else f.queue.push(go);
};
/** What MediaWiki tells the scripts of a page about it, in `mw.config`, and the address of its loader. Asked only for extensions that use `mw`. */
const facts = new Map();
async function mediawiki(x, title, wiki) {
  const origin = wikiOrigin(wiki),
    key = `${origin} ${title}`;
  if (!WIKIS.test(new URL(origin).hostname)) return null;
  if (facts.has(key)) return facts.get(key);
  const lang = document.documentElement.lang || 'en';
  const url = `${origin}/w/api.php?${new URLSearchParams({ action: 'query', format: 'json', formatversion: 2, titles: title, prop: 'info|pageprops', ppprop: 'wikibase_item', meta: 'siteinfo', siprop: 'general|namespaces' })}`;
  const r = await invoke('extension_fetch', { method: 'GET', url, headers: [], body: '', jar: null });
  const {
    pages: [p] = [{}],
    general = {},
    namespaces = {},
  } = JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(r.body), (c) => c.charCodeAt(0)))).query ?? {};
  const ns = p.ns ?? 0,
    name = title.replace(/ /g, '_'),
    host = new URL(origin).hostname,
    all = Object.values(namespaces);
  const config = {
    wgPageName: name,
    wgTitle: ns ? title.slice(title.indexOf(':') + 1) : title,
    wgRelevantPageName: name,
    wgArticleId: p.pageid ?? 0,
    wgRelevantArticleId: p.pageid ?? 0,
    wgRevisionId: p.lastrevid ?? 0,
    wgCurRevisionId: p.lastrevid ?? 0,
    wgNamespaceNumber: ns,
    wgCanonicalNamespace: namespaces[ns]?.canonical?.replace(/ /g, '_') ?? '',
    wgCanonicalSpecialPageName: false,
    wgIsMainPage: title === general.mainpage,
    wgIsArticle: true,
    wgIsRedirect: !!p.redirect,
    wgAction: 'view',
    wgPageContentModel: p.contentmodel ?? 'wikitext',
    wgContentLanguage: general.lang ?? 'en',
    wgPageContentLanguage: p.pagelanguage ?? general.lang ?? 'en',
    wgUserLanguage: lang,
    wgUserName: null,
    wgUserId: null,
    wgUserGroups: ['*'],
    wgCategories: [],
    wgRestrictionEdit: [],
    wgServer: `//${host}`,
    wgServerName: host,
    wgScript: '/w/index.php',
    wgScriptPath: '/w',
    wgArticlePath: '/wiki/$1',
    wgDBname: general.wikiid ?? '',
    wgSiteName: general.sitename ?? '',
    wgVersion: String(general.generator ?? '').replace(/^MediaWiki /, ''),
    wgWikibaseItemId: p.pageprops?.wikibase_item ?? null,
    wgFormattedNamespaces: Object.fromEntries(all.map((n) => [n.id, n.name])),
    wgNamespaceIds: Object.fromEntries(
      all.flatMap((n) =>
        [n.name, n.canonical].filter((s) => s !== undefined).map((s) => [s.toLowerCase().replace(/ /g, '_'), n.id]),
      ),
    ),
    skin: 'vector',
    debug: false,
  };
  const found = {
    slot: x.page.slot,
    config,
    loader: `${origin}/w/load.php?${new URLSearchParams({ lang, modules: 'startup', only: 'scripts', raw: 1, skin: 'vector' })}`,
  };
  if (facts.size > 50) facts.clear();
  facts.set(key, found);
  return found;
}
/** Attach to a frame of the shell: a page of the wiki with scripts of extensions. content() gives { html, title, keep }. */
export const scripted =
  (list, url, wiki, content, more = {}) =>
  (element) =>
    untrack(() => {
      // Scripts of your own pages may read from every site of Wikimedia, so what the others ask works with theirs too.
      const using = list.filter((s) => s.scripts.length && s.x.page.mediawiki).map((s) => s.x),
        uses = using.find((x) => x.id === WIKI_ACCOUNT) ?? using[0];
      // null: not known yet. Without an answer from the wiki, the page comes all the same.
      let there = $state(false),
        about = $state.raw(uses ? null : {}),
        first = true;
      const tab = tabs.active;
      if (uses)
        Promise.race([mediawiki(uses, content().title, wiki), new Promise((done) => setTimeout(done, 5000))]).then(
          (mw) => (about = mw ? { mw } : {}),
          (e) => {
            console.error(uses.name, e);
            about = {};
          },
        );
      $effect(() => {
        if (!there || !about) return;
        const { keep, ...page } = content();
        send(element.contentWindow, {
          wikimanitas: 0,
          ...page,
          ...about,
          url,
          scripts: list.flatMap((s) => s.scripts),
          styles: list.flatMap((s) => s.css.map((c) => ({ slot: s.x.page.slot, href: pageAddress(s.x, c) }))),
          keep: keep && !first,
        });
        first = false;
      });
      return frame('content', [...new Map(list.map((s) => [s.x.id, s.x])).values()], {
        tab,
        wiki,
        url,
        live: new Set(list.filter((s) => s.scripts.length).map((s) => s.x.id)),
        hello: () => (there = true),
        ...more,
      })(element);
    });
/** Another list of scripts or another address needs a new frame. */
export const frameKey = (list, url) =>
  list.length
    ? `${url} ${list.map((s) => `${s.scripts.join() || s.x.id}${s.x.version}`).join()} ${installed.round}`
    : '';
function sendIn(element, m) {
  const w = element.contentWindow,
    f = frames.get(w);
  if (f) later(f, () => send(w, { wikimanitas: 0, ...m }));
}
/** Gives a key to the scripts in a frame. */
export const pressIn = (element, { key, code, shiftKey }) => sendIn(element, { key: { key, code, shiftKey } });
/** Gives them something that happened on a screen of the app. Not when the frame only starts long after it: then a key would still close a tab while you do something else. */
export function echoIn(element, echo) {
  const w = element?.contentWindow,
    f = frames.get(w),
    since = performance.now();
  if (f)
    later(f, () => {
      if (performance.now() - since < 1500) send(w, { wikimanitas: 0, echo });
    });
}
const GONE = 'Could not establish connection. Receiving end does not exist.';
/** The frames of an extension, except the one that asks. */
const others = (x, kinds, not) =>
  [...frames]
    .filter(([w, f]) => !(f.host && w.closed && frames.delete(w)))
    .filter(([w, f]) => w !== not && kinds.includes(f.kind) && f.live.has(x.id));

/** The frames with scripts of an extension in a tab: [those that count, the rest]. A preview knows more about the page than the frame that stands for the screen around it. */
const inTab = (x, id, not) => {
  const all = others(x, ['content'], not).filter(([, f]) => f.tab === id),
    pages = all.filter(([, f]) => !f.scroll);
  return pages.length ? [pages, all.filter(([, f]) => f.scroll)] : [all, []];
};

// Answers from listeners that are still to come.
const answers = new Map();
let last = 0;
/** Sends a message to the listeners of an extension. The first answer counts. */
function deliver(x, list, message, sender, user) {
  if (!list.length) return Promise.reject(GONE);
  return Promise.any(
    list.map(
      ([w, f]) =>
        new Promise((good, bad) => {
          const id = ++last;
          answers.set(id, { good, bad, to: w, slot: x.page.slot });
          // The scripts of the background may still be loading.
          later(f, () => send(w, { wikimanitas: x.page.slot, deliver: id, message, sender, user }));
        }),
    ),
  ).catch((e) => {
    throw e.errors?.[0] ?? e;
  });
}

/** Tells parts of an extension that something happened. */
const tell = (x, event, args, kinds = ['background', 'options']) => {
  for (const [w, f] of others(x, kinds))
    later(f, () => send(w, { wikimanitas: x.page.slot, event, args: plain(args) }));
};
// A copy: what is in the state of the app cannot be sent as it is.
const plain = (v) => (v === undefined ? undefined : JSON.parse(JSON.stringify(v)));

// Connections: id -> { slot, from, to }. What comes from one side goes to the other.
const ports = new Map();
/** One window is gone or closed its side. */
function leave(id, p, w) {
  if (p.from !== w && !p.to.delete(w)) return;
  const end = (to) => {
    if (frames.has(to)) send(to, { wikimanitas: p.slot, port: id, end: true });
  };
  if (p.from === w) {
    ports.delete(id);
    p.to.forEach(end);
  } else if (!p.to.size) {
    ports.delete(id);
    end(p.from);
  }
}
function onPort(x, { port: id, open, message, end }, f, w) {
  const slot = x.page.slot;
  if (typeof id !== 'string' || !id.startsWith(`${slot}-`)) return;
  if (open) {
    if (ports.has(id)) return;
    const to = typeof open.tab === 'number' ? inTab(x, open.tab, w)[0] : others(x, ['background', 'options'], w);
    if (!to.length) {
      send(w, { wikimanitas: slot, port: id, end: true });
      return;
    }
    ports.set(id, { slot, from: w, to: new Set(to.map(([y]) => y)) });
    for (const [y, g] of to)
      later(g, () =>
        send(y, { wikimanitas: slot, port: id, open: { name: String(open.name ?? ''), sender: senderOf(x, f) } }),
      );
    return;
  }
  const p = ports.get(id);
  if (!p || p.slot !== slot || (p.from !== w && !p.to.has(w))) return;
  if (end) {
    leave(id, p, w);
    return;
  }
  for (const y of p.from === w ? p.to : [p.from])
    later(frames.get(y), () => send(y, { wikimanitas: slot, port: id, message }));
}

// Alarms: extension -> name -> { alarm, timer }. They last as long as the background, which always stays loaded.
const alarms = new Map();
const stopAlarms = (id) => {
  for (const a of alarms.get(id)?.values() ?? []) clearTimeout(a.timer);
  alarms.delete(id);
};
const MINUTE = 60000;
function setAlarm(x, name, { when, delayInMinutes, periodInMinutes } = {}) {
  if (!alarms.has(x.id)) alarms.set(x.id, new Map());
  const mine = alarms.get(x.id),
    every = Number(periodInMinutes) || 0;
  if (!mine.has(name) && mine.size >= 100) throw new Error('Too many alarms');
  clearTimeout(mine.get(name)?.timer);
  const at = Number(when) || Date.now() + (Number(delayInMinutes ?? periodInMinutes) || 0) * MINUTE;
  // A browser does not go below half a minute for one that repeats either.
  const a = { alarm: { name, scheduledTime: at, ...(every && { periodInMinutes: Math.max(every, 0.5) }) } };
  const wait = () => {
    const left = a.alarm.scheduledTime - Date.now();
    // A timer cannot wait longer than 24 days.
    if (left > 2 ** 31 - 1) {
      a.timer = setTimeout(wait, 2 ** 31 - 1);
      return;
    }
    a.timer = setTimeout(
      () => {
        tell(x, 'alarms.onAlarm', [{ ...a.alarm }]);
        if (every) {
          a.alarm.scheduledTime = Date.now() + a.alarm.periodInMinutes * MINUTE;
          wait();
        } else mine.delete(name);
      },
      Math.max(0, left),
    );
  };
  mine.set(name, a);
  wait();
}

/** What each extension did to its button: id -> { title, badge, color, popup, off, tabs: { id: the same } }. */
const buttons = $state({});
/** The buttons of the extensions, as they are for this tab: [{ x, title, icon, badge, color, popup, off }]. */
export const actions = () =>
  onPages()
    .filter((x) => x.page.action || x.page.sidebar)
    .map((x) => {
      const { tabs: per, ...all } = buttons[x.id] ?? {};
      // A panel without a button would be out of reach.
      return {
        x,
        badge: '',
        color: '',
        off: false,
        ...(x.page.action ?? { ...panelOf(x), popup: '', panel: true }),
        ...all,
        ...per?.[tabs.active],
      };
    });
/** Sets something of the button, or null for how it was; only for one tab with `tabId`. */
function setButton(x, tabId, key, value) {
  if (!buttons[x.id]) buttons[x.id] = { tabs: {} };
  const all = buttons[x.id],
    one = typeof tabId === 'number';
  if (one && !all.tabs[tabId]) all.tabs[tabId] = {};
  const to = one ? all.tabs[tabId] : all;
  if (value === null) delete to[key];
  else to[key] = value;
}
const getButton = (x, tabId, key) =>
  ({ badge: '', off: false, ...x.page.action, ...buttons[x.id], ...buttons[x.id]?.tabs[tabId] })[key];
/** A click on the button of an extension. */
export function press({ x, popup, off, panel }) {
  if (off) return;
  if (panel) setSidebar(x, sidebar.id !== x.id);
  else if (popup) shown.page = { x, path: popup, popup: true };
  else
    tell(
      x,
      'action.onClicked',
      [
        seen(
          x,
          tabs.list.find((t) => t.id === tabs.active),
        ),
        {},
      ],
      ['background'],
    );
}

const MAC = /mac/i.test(navigator.platform);
/** Runs the shortcut of an extension, if this key is one. */
export function shortcut(e) {
  for (const x of onPages())
    for (const { name, keys } of x.page.shortcuts)
      if (pressed(keys, e, MAC)) {
        if (name === '_execute_sidebar_action') {
          if (x.page.sidebar) setSidebar(x, sidebar.id !== x.id);
        } else if (/^_execute_(browser_)?action$/.test(name)) {
          const a = actions().find((y) => y.x.id === x.id);
          if (a) press(a);
        } else
          tell(
            x,
            'commands.onCommand',
            [
              name,
              seen(
                x,
                tabs.list.find((t) => t.id === tabs.active),
              ),
            ],
            ['background'],
          );
        return true;
      }
  return false;
}

/** What each extension has for the menu of a page. */
const listed = {};
const CONTEXTS = ['all', 'page', 'link', 'image', 'video', 'audio', 'editable', 'selection'];
/** Everything extensions have for the menu of a page: [{ x, f, item }]. A user script has its items in its own frame. */
const itemsIn = (f) => [
  ...f.menu.map((item) => ({ x: f.xs.find((y) => y.id === item.x), f, item })),
  ...f.xs.flatMap((x) => (listed[x.id] ?? []).map((item) => ({ x, item }))),
];
const itemHere = ({ x, item }, f, on, link) => {
  // An extension knows its own pages by the scheme of Firefox.
  const own = (p, url) =>
    p.startsWith('moz-extension://') && globs(p.replace('moz-extension:', SHELL.split('/')[0]), url);
  const to = item.contexts ?? ['page'],
    fit = (list, url) => !list?.length || list.some((p) => p === '<all_urls>' || own(p, url) || fits(p, url));
  if (item.viewTypes?.length && !item.viewTypes.includes(f.view ?? 'tab')) return false;
  return (
    ((to.includes('all') && on[0] !== 'tab') || on.some((c) => to.includes(c))) &&
    item.visible !== false &&
    fit(item.documentUrlPatterns, f.url) &&
    (!link || !on.includes('link') || fit(item.targetUrlPatterns, link)) &&
    !!x
  );
};
/** Tells a page where a right-click has something to offer. */
function offer() {
  for (const [w, f] of frames)
    if (f.kind === 'content' && !f.act && !f.scroll) {
      const on = CONTEXTS.filter((c) =>
        itemsIn(f).some(
          ({ item }) => item.visible !== false && item.type !== 'separator' && (item.contexts ?? ['page']).includes(c),
        ),
      );
      if (String(on) !== String(f.offered ?? [])) {
        f.offered = on;
        later(f, () => send(w, { wikimanitas: 0, menus: on }));
      }
    }
}
/** The items of `all` for a place, for the menu of the app: [{ title, from, apart, run }]. An item inside another one has the names of both.
 *  What is switched off, itself or by what it is in, only comes along with `off`.
 *  `info` is what the extension hears about the click, and `f` has the address and the tab. */
function itemsAt(all, f, on, info, off = false) {
  let apart = false;
  return all
    .filter((e) => itemHere(e, f, on, info.linkUrl))
    .flatMap(({ x, f: own, item }) => {
      const siblings = all.filter((o) => o.x === x);
      if (item.type === 'separator') {
        apart = true;
        return [];
      }
      if (siblings.some((o) => o.item.parentId === item.id)) return [];
      const names = [];
      for (let i = item, n = 0; i && n < 5; n++, i = siblings.find((o) => o.item.id === i.parentId)?.item) {
        if (i.enabled === false && !off) return [];
        names.unshift(
          String(i.title ?? '')
            .replace(/&(?=\S)/g, '')
            .replaceAll('%s', info.selectionText ?? ''),
        );
      }
      const ticks = item.type === 'checkbox' || item.type === 'radio',
        line = apart;
      apart = false;
      return [
        {
          id: item.id,
          title: `${item.checked ? '✓ ' : ''}${names.filter(Boolean).join(' › ') || x.name}`.trim().slice(0, 120),
          from: x.name,
          icon: x.icon || x.page.action?.icon,
          apart: line,
          run: (e) => {
            const was = !!item.checked;
            if (ticks) {
              if (item.type === 'radio')
                for (const o of siblings)
                  if (o.item.type === 'radio' && o.item.parentId === item.parentId) o.item.checked = false;
              item.checked = item.type === 'radio' || !was;
              keepMenu(x);
            }
            const modifiers = [
              e?.shiftKey && 'Shift',
              e?.altKey && 'Alt',
              e?.ctrlKey && 'Ctrl',
              e?.metaKey && 'Command',
            ].filter(Boolean);
            const args = [
              {
                ...info,
                modifiers,
                button: e?.button ?? 0,
                menuItemId: item.id,
                ...(item.parentId !== undefined && { parentMenuItemId: item.parentId }),
                ...(ticks && { checked: item.checked, wasChecked: was }),
              },
              seen(
                x,
                tabs.list.find((t) => t.id === f.tab),
              ),
            ];
            if (own)
              send(own.element.contentWindow, {
                wikimanitas: x.page.slot,
                event: 'contextMenus.onClicked',
                args: plain(args),
              });
            else tell(x, 'contextMenus.onClicked', args);
          },
        },
      ];
    });
}
// The menu that is open: { xs, build }. An extension can change its items while it is, and then ask for `refresh`.
let openMenu = null;
/** The menu of the app is closed. */
export function menuClosed() {
  if (openMenu) for (const x of openMenu.xs) tell(x, 'contextMenus.onHidden', []);
  openMenu = null;
}
/** Makes the menu for a place, and tells the extensions that it opens. `more` is what the app itself needs for it.
 *  With `quiet` an extension only gets the selected text when you choose something of it. */
function menuFor(of, f, on, info, more, quiet = false) {
  menuClosed();
  const build = () => ({ ...more, items: itemsAt(of(), f, on, info) });
  const detail = build(),
    tab = tabs.list.find((t) => t.id === f.tab);
  const xs = [...new Set(of().map((e) => e.x))].filter((x) => !x.page.userscript);
  openMenu = { xs, build };
  const { selectionText, ...rest } = info;
  // An extension also hears of its items that are switched off: it may switch them on now.
  const offered = itemsAt(of(), f, on, info, true);
  for (const x of xs)
    tell(x, 'contextMenus.onShown', [
      { ...(quiet ? rest : info), contexts: on, menuIds: offered.filter((i) => i.from === x.name).map((i) => i.id) },
      seen(x, tab),
    ]);
  return detail;
}
const listedFor = (xs) => xs.flatMap((x) => (listed[x.id] ?? []).map((item) => ({ x, item })));
/** The menu of a tab, with what extensions add to it. */
export const tabMenu = (t, place) =>
  menuFor(
    () => listedFor(onPages()),
    { tab: t.id, url: urlOf(t) },
    ['tab'],
    { pageUrl: urlOf(t), editable: false },
    { ...place, id: t.id },
  );
/** The menu for a place on a screen of the app or in a field with text. `link` is as linkUnder gives it. */
export function screenMenu({ link, text, image, field }, place) {
  const t = tabs.list.find((y) => y.id === tabs.active),
    some = !!(link || image || field || text);
  // A screen of the app is on no wiki. What is for the whole page, such as translating it, only comes along if it does not ask for a web address, as in Firefox.
  // For a selection or a link there is an address, because many extensions only offer something on the web.
  const url = t.kind === 'page' || !some ? urlOf(t) : pageUrl(SCREEN, t.wiki);
  const own = field ? null : [...frames.values()].find((f) => f.scroll && f.tab === t.id);
  const of = () => [
    ...(own?.menu ?? []).map((item) => ({ x: own.xs.find((y) => y.id === item.x), f: own, item })),
    ...listedFor(onPages().filter((x) => worksIn(x, field ? 'fields' : 'screens'))),
  ];
  const linkUrl = link && (link.url ?? pageUrl(link.title, link.wiki ?? t.wiki)),
    on = [link && 'link', image && 'image', field && 'editable', text && 'selection'].filter(Boolean);
  const info = {
    pageUrl: url,
    frameId: 0,
    editable: !!field,
    ...(link && { linkUrl, linkText: link.title ?? link.url }),
    ...(text && { selectionText: text }),
    ...(image && { srcUrl: image, mediaType: 'image' }),
  };
  return menuFor(of, { tab: t.id, url }, on.length ? on : ['page'], info, { link, label: t.name, ...place }, true);
}
/** The menu of the button of an extension, or nothing if there is nothing in it. */
export function buttonMenu(x, place) {
  const t = tabs.list.find((y) => y.id === tabs.active);
  const m = menuFor(
    () => listedFor([x]),
    { tab: t.id, url: urlOf(t) },
    ['action', 'browser_action'],
    { pageUrl: urlOf(t), editable: false },
    { ...place, button: x, label: x.name },
  );
  return m.items.length || x.page.options ? m : null;
}
/** The menu that a page of an extension asks for in the place of the ordinary one, such as for a tab in its panel. */
function insteadMenu(x, f, { over, x: left, y: top, target }) {
  const r = f.element.getBoundingClientRect(),
    tab = over.context === 'tab' ? Number(over.tabId) : tabs.active;
  if (!tabs.list.some((t) => t.id === tab)) return;
  const url = f.url || f.element.src,
    view = { dialog: 'popup', sidebar: 'sidebar' }[f.view] ?? 'tab';
  const detail = menuFor(
    () => listedFor([x]),
    { tab, url, view },
    [over.context ?? 'page'],
    { pageUrl: url, viewType: view, editable: false, targetElementId: target },
    { label: x.name, from: f.element, x: r.left + Number(left), y: r.top + Number(top) },
  );
  if (detail.items.length) dispatchEvent(new CustomEvent('previewlink', { detail }));
  else menuClosed();
}
/** An extension often makes its menu only when it is installed, so it stays. */
async function keepMenu(x) {
  offer();
  if (x.page.userscript) return;
  const d = await storage(x);
  d.menu = plain(listed[x.id] ?? []);
  await save(x, d);
}
/** The items that this frame may change: the list itself. */
const menuOf = (x, f) => (x.page.userscript ? f.menu : (listed[x.id] ??= []));

// What each extension stored, read once: { version, local, sync, session, menu }. `session` is only here, until the app closes.
const stored = new Map();
const storage = (x) => {
  if (!stored.has(x.id))
    stored.set(
      x.id,
      invoke('extension_stored', { id: x.id })
        .then((d) => ({
          version: d.version,
          local: d.local ?? {},
          sync: d.sync ?? {},
          session: {},
          menu: d.menu ?? [],
          scripts: d.scripts ?? { user: [], content: [] },
          talk: d.talk ?? false,
        }))
        .catch((e) => {
          stored.delete(x.id);
          throw e;
        }),
    );
  return stored.get(x.id);
};
/** After removing an extension: what it left behind goes too. */
export async function forget({ id, page }) {
  stored.delete(id);
  delete buttons[id];
  delete listed[id];
  delete sidebar.set[id];
  siteTabs.delete(id);
  if (sidebar.id === id) setSidebar(null, false);
  if (!page) return;
  for (const t of tabs.list.filter((y) => y.kind === 'extension' && y.s.id === id)) closetab(t.id);
  // What its pages kept in the webview can only be removed from its own address.
  const host = `x${page.slot}`,
    e = document.createElement('iframe'),
    stop = new AbortController();
  await new Promise((done) => {
    addEventListener(
      'message',
      (m) => {
        if (m.source === e.contentWindow && m.data?.wikimanitasCleared) done();
      },
      { signal: stop.signal },
    );
    setTimeout(done, 3000);
    Object.assign(e, { hidden: true, src: address(host, '_clear.html') });
    e.setAttribute('sandbox', 'allow-scripts allow-same-origin');
    document.body.append(e);
  });
  stop.abort();
  e.remove();
}
const save = (x, { session, ...data }) => invoke('extension_store', { id: x.id, data });
async function change(x, area, next) {
  const d = await storage(x),
    old = d[area],
    now = next({ ...old });
  // Before saving, so that a second change right after this one builds on it.
  d[area] = now;
  if (area !== 'session') await save(x, d);
  const changes = {};
  for (const k of new Set([...Object.keys(old), ...Object.keys(now)]))
    if (JSON.stringify(old[k]) !== JSON.stringify(now[k]))
      changes[k] = { ...(k in old && { oldValue: old[k] }), ...(k in now && { newValue: now[k] }) };
  if (Object.keys(changes).length)
    for (const [w] of others(x, ['content', 'background', 'options']))
      send(w, { wikimanitas: x.page.slot, event: 'storage.onChanged', args: [changes, area] });
}
const areaOf = (a) => {
  if (!['local', 'sync', 'session'].includes(a)) throw new Error('Unknown storage area');
  return a;
};

const urlOf = (t, x) => {
  if (t.kind === 'page') return pageUrl(t.s.title ?? t.name, t.wiki);
  // Which page of an extension it is, is only for that extension.
  const own = t.kind === 'extension' && (!x || t.s.id === x.id) && onPages().find((y) => y.id === t.s.id);
  // As `about:preferences` in Firefox. An extension may show this to the user.
  return own ? pageAddress(own, t.s.path) : `about:${t.kind}`;
};
const LOGO = `data:image/svg+xml,${encodeURIComponent(logo)}`;
/** The picture of a tab: that of its extension or its wiki, and for the rest of the app its logo. */
const tabIcon = (t) => {
  const own = t.kind === 'extension' && onPages().find((y) => y.id === t.s.id)?.page;
  if (own) return own.action?.icon || own.sidebar?.icon || LOGO;
  if (['start', 'settings', 'log', 'figures', 'trash', 'news', 'iabot', 'chat', 'extension'].includes(t.kind))
    return LOGO;
  return `https://${['item', 'wikidata', 'versions'].includes(t.kind) ? 'www.wikidata.org' : hostOf(t.wiki)}/favicon.ico`;
};
/** When you were last on a tab: id -> time. */
const accessed = new Map();
/** A tab of the app as an extension sees it. All tabs are in one window. What is in it, only with the permission for that. */
const seen = (x, t) => {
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
const senderOf = (x, f) => ({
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
const tabOf = (id) => {
  const t = tabs.list.find((y) => y.id === id);
  if (!t) throw new Error(`Invalid tab ID: ${id}`);
  return t;
};
/** The tab for a function where its number may be left out, and the rest: [tab, props]. */
const target = (args, f) =>
  typeof args[0] === 'number' ? [tabOf(args[0]), args[1]] : [tabOf(f.tab ?? tabs.active), args[0] ?? args[1]];
const inWindow = (id) => id === undefined || id === 1 || id === -2;
const theWindow = (x, q) => ({
  id: 1,
  focused: document.hasFocus(),
  type: 'normal',
  state: 'normal',
  incognito: false,
  alwaysOnTop: false,
  ...(q?.populate && { tabs: tabs.list.map((t) => seen(x, t)) }),
});
/** The page in a tab, if the extension may put something in it. */
function pageIn(x, id) {
  tabOf(id);
  const found = [...frames].find(
    ([, f]) => f.kind === 'content' && !f.act && !f.scroll && f.tab === id && f.xs.some((y) => y.id === x.id),
  );
  if (!found) throw new Error('There is no preview in this tab');
  if (!has(x, 'activeTab') && !x.page.hosts.some((p) => fits(p, found[1].url)))
    throw new Error('Missing host permission for the tab');
  return found;
}
const fileOf = (s) => String(s).replace(/^\.?\//, '');
/** Runs files or the text of a function in a page: the preview in a tab, or the frame `at`. */
function inject(x, tab, what, at = pageIn(x, tab)) {
  const [w, f] = at;
  return new Promise((good, bad) => {
    const id = ++last;
    answers.set(id, { good: (value) => good([{ frameId: 0, result: value ?? null }]), bad, to: w, slot: 0 });
    later(f, () => {
      f.live.add(x.id);
      send(w, { wikimanitas: 0, run: { id, slot: x.page.slot, ...what } });
    });
  });
}
function dress(x, tab, { css, code, file, files }, off = false, at = pageIn(x, tab)) {
  const [w, f] = at,
    text = css ?? code,
    slot = x.page.slot;
  const all =
    text === undefined
      ? [].concat(files ?? file ?? []).map((n) => ({ href: pageAddress(x, fileOf(n)) }))
      : [{ text: String(text) }];
  for (const one of all) later(f, () => send(w, { wikimanitas: 0, dress: { slot, off, ...one } }));
}
/** May this extension have cookies of this site? Never those of a wiki: with them it could publish in your name. */
const jarFor = (x, u) =>
  has(x, 'cookies') &&
  x.page.net.some((p) => fitsSite(p, u.href)) &&
  !WIKIS.test(u.hostname) &&
  u.origin !== wikiOrigin('');
/** The sites that each extension uses with a login: id -> names. They open in the window of the app, so that the login gets here. */
const sites = new Map();
function uses(x, u) {
  if (!sites.has(x.id)) sites.set(x.id, new Set());
  sites.get(x.id).add(u.hostname.replace(/^www\./, ''));
}
const isSite = (x, u) =>
  [...(sites.get(x.id) ?? [])].some(
    (h) => u.hostname === h || u.hostname.endsWith(`.${h}`) || h.endsWith(`.${u.hostname.replace(/^www\./, '')}`),
  );
const cookieSeen = ({ name, value, domain, hostOnly, path, secure, httpOnly, expires }) => ({
  name,
  value,
  domain: hostOnly ? domain : `.${domain}`,
  hostOnly,
  path,
  secure,
  httpOnly,
  session: !expires,
  ...(expires && { expirationDate: expires }),
  sameSite: 'no_restriction',
  storeId: 'firefox-default',
  firstPartyDomain: '',
  partitionKey: null,
});
/** The address for a function about cookies. */
function cookieUrl(x, url) {
  needs(x, 'cookies');
  const u = new URL(url);
  if (!jarFor(x, u)) throw new Error(`This extension may not use the cookies of ${u.host}`);
  uses(x, u);
  return u.href;
}
/** Sends a request to an address that this extension may use, also after every redirect. */
async function request(x, { url, method = 'GET', headers = [], body = '', redirect = 'follow', cookies = false }) {
  if (body.length > 14e6) throw new Error('This is too much to send');
  for (let n = 0; n < 10; n++) {
    const u = new URL(url);
    if (!x.page.net.some((p) => fitsSite(p, u.href))) throw new Error(`This extension may not use ${u.host}`);
    // Without your account an edit would still be public, under your address. You approve what is published.
    if (!/^(GET|HEAD)$/.test(method) && (WIKIS.test(u.hostname) || u.origin === wikiOrigin('')))
      throw new Error('Extensions can only read from a wiki');
    const jar = cookies && jarFor(x, u) ? x.id : null;
    if (jar) uses(x, u);
    const r = await invoke('extension_fetch', { method, url: u.href, headers, body, jar });
    const to = [301, 302, 303, 307, 308].includes(r.status) && r.headers.find(([k]) => k === 'location')?.[1];
    if (!to || redirect === 'manual') return { ...r, url: u.href };
    if (redirect === 'error') throw new Error('The address leads elsewhere');
    const next = new URL(to, u);
    if (next.origin !== u.origin) headers = headers.filter(([k]) => !/^(authorization|cookie)$/i.test(k));
    if (r.status === 303 ? method !== 'HEAD' : r.status < 303 && method === 'POST') {
      method = 'GET';
      body = '';
      headers = headers.filter(([k]) => !/^content-/i.test(k));
    }
    url = next.href;
  }
  throw new Error('Too many redirects');
}
/** Scripts that an extension chose for pages itself, with `userScripts` or `scripting`. They stay until it takes them away or is updated. */
async function registered(x, f, w) {
  if (x.page.userscript || !(has(x, 'scripting') || has(x, 'userScripts')) || !x.page.hosts.some((p) => fits(p, f.url)))
    return;
  const { scripts, talk } = await storage(x),
    some = (list, test) => (list ?? []).some((p) => test(p, f.url));
  const out = (s) => some(s.excludeMatches, fits) || some(s.excludeGlobs, globs);
  for (const s of scripts.content)
    if (some(s.matches, fits) && !out(s)) {
      if (s.css?.length) dress(x, f.tab, { files: s.css }, false, [w, f]);
      if (s.js?.length) await inject(x, f.tab, { files: s.js.map(fileOf) }, [w, f]);
    }
  // Here a glob is another way to choose a page, not one more condition.
  for (const s of scripts.user)
    if ((some(s.matches, fits) || some(s.includeGlobs, globs)) && !out(s))
      await inject(x, f.tab, userRun(x, s.js, talk), [w, f]).catch((e) => console.error(x.name, s.id, e));
}
const userRun = (x, js, talk) => ({
  talk,
  user: []
    .concat(js ?? [])
    .map((s) => (s.code !== undefined ? { code: String(s.code) } : { href: pageAddress(x, fileOf(s.file)) })),
});
/** The functions to keep such a list, which are the same for both kinds. */
const keeping = (kind, permission) => {
  const change = async (x, next) => {
    needs(x, permission);
    const d = await storage(x),
      list = next(d.scripts[kind]);
    d.scripts = { ...d.scripts, [kind]: list };
    await save(x, d);
  };
  const check = (s) => {
    if (typeof s?.id !== 'string' || !s.id || s.id.startsWith('_')) throw new Error('Every script needs an id');
    if (!s.matches?.length && !s.includeGlobs?.length)
      throw new Error(`Script ${s.id} does not say on which pages it works`);
    return s;
  };
  return {
    add: (x, [list = []]) =>
      change(x, (old) => {
        const ids = new Set(old.map((s) => s.id));
        for (const s of list) {
          if (ids.has(check(s).id)) throw new Error(`Duplicate script ID '${s.id}'`);
          ids.add(s.id);
        }
        return [...old, ...list];
      }),
    list: async (x, [q]) => {
      needs(x, permission);
      const all = (await storage(x)).scripts[kind];
      return q?.ids ? all.filter((s) => q.ids.includes(s.id)) : all;
    },
    update: (x, [list = []]) =>
      change(x, (old) => {
        for (const s of list) if (!old.some((o) => o.id === s.id)) throw new Error(`Nonexistent script ID '${s.id}'`);
        return old.map((o) => check({ ...o, ...list.find((s) => s.id === o.id) }));
      }),
    remove: (x, [q]) => change(x, (old) => (q?.ids ? old.filter((s) => !q.ids.includes(s.id)) : [])),
  };
};
const contentScripts = keeping('content', 'scripting'),
  userScripts = keeping('user', 'userScripts');
const needs = (x, p) => {
  if (!has(x, p)) throw new Error(`This needs the permission "${p}"`);
};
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
const siteTabs = new Map();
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
listen('extension-cookies', ({ payload: { id, changes } }) => {
  const x = onPages().find((y) => y.id === id);
  if (x && has(x, 'cookies'))
    for (const { cookie, removed } of changes)
      if (jarFor(x, new URL(`https://${cookie.domain}/`)))
        tell(x, 'cookies.onChanged', [
          { cookie: cookieSeen(cookie), removed, cause: removed ? 'expired' : 'explicit' },
        ]);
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
/** No colours, as Firefox says with its default theme. An extension then uses its own for light and dark, and the CSS that somebody
 * wrote for it counts: Tab Center Reborn puts the colours of a theme on its page in a way that wins from that CSS. */
const THEME = { colors: null, images: null, properties: null };
// A click in a frame takes the focus from this document, but not from the window.
let focused = true;
const focus = () =>
  setTimeout(() => {
    if (focused === document.hasFocus()) return;
    focused = !focused;
    for (const x of withBackground()) if (has(x, 'tabs')) tell(x, 'windows.onFocusChanged', [focused ? 1 : -1]);
  }, 50);
addEventListener('focus', focus);
addEventListener('blur', focus);
const closedSeen = (x, t) => ({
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
/** Opens a page in the editor with a template on top. Nothing is published: SinglePage.svelte puts it in the text. */
function putOnTop({ title, top }, wiki) {
  const t = tabs.list.find((y) => y.kind === 'page' && y.wiki === wiki && y.s.id && y.name === title);
  if (t) {
    t.s.top = top;
    choose(t.id);
  } else openScreen('page', { title, top }, title, wiki);
}
/** Opens a page of the wiki of this tab here, and anything else in the browser. */
async function openTab({ url, active = true, index, windowId, openerTabId }, from, x) {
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
/** A picture for a button, with the picture itself in the address. */
const iconOf = (s) => {
  if (s && !(String(s).startsWith('data:image/') && s.length < 400_000)) throw new Error('This picture cannot be used');
  return s || null;
};
function setPanel(x, key, value) {
  if (!sidebar.set[x.id]) sidebar.set[x.id] = {};
  if (value === null) delete sidebar.set[x.id][key];
  else sidebar.set[x.id][key] = value;
}
const missing = (text) => async () => {
  say(text, true);
  throw new Error(text);
};
// Closing a tab also clears the status line, so a message waits a moment.
const has = (x, p) => x.permissions.includes(p);
/** Every function: (extension, its arguments, the frame that asks, its window). */
const API = {
  'storage.get': async (x, [area, keys]) => {
    const all = (await storage(x))[areaOf(area)];
    if (keys === null) return all;
    const list = typeof keys === 'string' ? [keys] : Array.isArray(keys) ? keys : Object.keys(keys);
    return Object.fromEntries(
      list.flatMap((k) =>
        Object.hasOwn(all, k) ? [[k, all[k]]] : Array.isArray(keys) || typeof keys === 'string' ? [] : [[k, keys[k]]],
      ),
    );
  },
  'storage.set': (x, [area, items]) => change(x, areaOf(area), (d) => ({ ...d, ...items })),
  'storage.remove': (x, [area, keys]) =>
    change(x, areaOf(area), (d) => {
      for (const k of [].concat(keys)) delete d[k];
      return d;
    }),
  'storage.clear': (x, [area]) => change(x, areaOf(area), () => ({})),
  'runtime.sendMessage': (x, [message], f, w) =>
    deliver(x, others(x, ['background', 'options'], w), message, senderOf(x, f)),
  'net.fetch': (x, [how]) => request(x, how),
  'runtime.openOptionsPage': async (x) => showOptions(x),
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
  'tabs.executeScript': async (x, args, f) => {
    const [t, { file, code } = {}] = target(args, f);
    // The value of a piece of code is only known when it is one expression.
    if (file === undefined) await inject(x, t.id, { func: `function () {\n${code}\n}` });
    else await inject(x, t.id, { files: [fileOf(file)] });
    return [null];
  },
  'tabs.insertCSS': async (x, args, f) => {
    const [t, what = {}] = target(args, f);
    dress(x, t.id, what);
  },
  'tabs.removeCSS': async (x, args, f) => {
    const [t, what = {}] = target(args, f);
    dress(x, t.id, what, true);
  },
  'scripting.executeScript': (x, [{ target: to, files, func, args } = {}]) => {
    needs(x, 'scripting');
    return inject(x, to?.tabId, func ? { func: String(func), args } : { files: [].concat(files ?? []).map(fileOf) });
  },
  'scripting.insertCSS': async (x, [{ target: to, ...what } = {}]) => {
    needs(x, 'scripting');
    dress(x, to?.tabId, what);
  },
  'scripting.removeCSS': async (x, [{ target: to, ...what } = {}]) => {
    needs(x, 'scripting');
    dress(x, to?.tabId, what, true);
  },
  'scripting.registerContentScripts': contentScripts.add,
  'scripting.getRegisteredContentScripts': contentScripts.list,
  'scripting.updateContentScripts': contentScripts.update,
  'scripting.unregisterContentScripts': contentScripts.remove,
  'userScripts.register': userScripts.add,
  'userScripts.getScripts': userScripts.list,
  'userScripts.update': userScripts.update,
  'userScripts.unregister': userScripts.remove,
  // All user scripts of an extension share one world, so its settings count for all of them.
  'userScripts.configureWorld': async (x, [{ messaging } = {}]) => {
    needs(x, 'userScripts');
    const d = await storage(x);
    d.talk = !!messaging;
    await save(x, d);
  },
  'userScripts.resetWorldConfiguration': async (x) => {
    needs(x, 'userScripts');
    const d = await storage(x);
    d.talk = false;
    await save(x, d);
  },
  'userScripts.getWorldConfigurations': async (x) => {
    needs(x, 'userScripts');
    const { talk } = await storage(x);
    return talk ? [{ worldId: '', messaging: true }] : [];
  },
  'userScripts.execute': async (x, [{ js, target: to } = {}]) => {
    needs(x, 'userScripts');
    return inject(x, to?.tabId, userRun(x, js, (await storage(x)).talk));
  },
  'userScripts.message': async (x, [message], f, w) => {
    if (!(await storage(x)).talk) throw new Error(GONE);
    return deliver(
      x,
      others(x, ['background', 'options'], w),
      message,
      { ...senderOf(x, f), userScriptWorldId: '' },
      true,
    );
  },
  'alarms.create': async (x, [name, info]) => {
    needs(x, 'alarms');
    if (typeof name === 'string') setAlarm(x, name, info);
    else setAlarm(x, '', name);
  },
  'alarms.get': async (x, [name = '']) => alarms.get(x.id)?.get(name)?.alarm,
  'alarms.getAll': async (x) => [...(alarms.get(x.id)?.values() ?? [])].map((a) => a.alarm),
  'alarms.clear': async (x, [name = '']) => {
    const mine = alarms.get(x.id);
    clearTimeout(mine?.get(name)?.timer);
    return !!mine?.delete(name);
  },
  'alarms.clearAll': async (x) => {
    const some = alarms.has(x.id);
    stopAlarms(x.id);
    return some;
  },
  'action.setIcon': async (x, [{ icon, tabId } = {}]) => setButton(x, tabId, 'icon', iconOf(icon)),
  'action.setTitle': async (x, [{ title, tabId } = {}]) =>
    setButton(x, tabId, 'title', title ? String(title).slice(0, 200) : null),
  'action.getTitle': async (x, [{ tabId } = {}]) => getButton(x, tabId, 'title'),
  'action.setBadgeText': async (x, [{ text, tabId } = {}]) =>
    setButton(x, tabId, 'badge', (text ?? null) === null ? null : String(text).slice(0, 8)),
  'action.getBadgeText': async (x, [{ tabId } = {}]) => getButton(x, tabId, 'badge'),
  // As in a browser: a name of CSS or [r, g, b, a].
  'action.setBadgeBackgroundColor': async (x, [{ color, tabId } = {}]) => {
    const css = Array.isArray(color)
      ? `rgb(${color.slice(0, 3).map(Number).join(' ')} / ${Number(color[3] ?? 255) / 255})`
      : color;
    setButton(x, tabId, 'color', css && CSS.supports('color', css) ? css : null);
  },
  'action.setPopup': async (x, [{ popup, tabId } = {}]) =>
    setButton(
      x,
      tabId,
      'popup',
      popup === null || popup === undefined ? null : fileOf(String(popup).replace(pageAddress(x), '')),
    ),
  'action.getPopup': async (x, [{ tabId } = {}]) => {
    const p = getButton(x, tabId, 'popup');
    return p ? pageAddress(x, p) : '';
  },
  'action.enable': async (x, [tabId]) => setButton(x, tabId, 'off', false),
  'action.disable': async (x, [tabId]) => setButton(x, tabId, 'off', true),
  'action.isEnabled': async (x, [about]) => !getButton(x, about?.tabId ?? about, 'off'),
  'action.openPopup': async (x) => {
    const a = actions().find((y) => y.x.id === x.id);
    if (!a?.popup) throw new Error('This extension has no popup');
    press(a);
  },
  'contextMenus.create': async (x, [item = {}], f) => {
    needs(x, 'contextMenus');
    const list = menuOf(x, f),
      n = list.findIndex((o) => o.id === item.id && (!x.page.userscript || o.x === x.id));
    if (list.length >= 100 && n < 0) throw new Error('Too many items in the menu');
    const made = x.page.userscript ? { ...item, x: x.id } : item;
    if (n < 0) list.push(made);
    else list[n] = made;
    await keepMenu(x);
  },
  'contextMenus.update': async (x, [id, props], f) => {
    const item = menuOf(x, f).find((o) => o.id === id);
    if (!item) throw new Error(`Cannot find menu item with id ${id}`);
    Object.assign(item, props);
    await keepMenu(x);
  },
  'contextMenus.remove': async (x, [id], f) => {
    const list = menuOf(x, f);
    for (let n = list.length; n--;) if (list[n].id === id || list[n].parentId === id) list.splice(n, 1);
    await keepMenu(x);
  },
  'contextMenus.refresh': async (x) => {
    if (openMenu?.xs.some((y) => y.id === x.id))
      dispatchEvent(new CustomEvent('previewlink', { detail: openMenu.build() }));
  },
  'contextMenus.removeAll': async (x, _, f) => {
    const list = menuOf(x, f);
    for (let n = list.length; n--;) if (!x.page.userscript || list[n].x === x.id) list.splice(n, 1);
    await keepMenu(x);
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
  'cookies.get': async (x, [{ url, name } = {}]) => {
    const c = (await invoke('extension_cookies', { id: x.id, url: cookieUrl(x, url) }))
      .filter((y) => y.name === name)
      .sort((a, b) => b.path.length - a.path.length)[0];
    return c ? cookieSeen(c) : null;
  },
  'cookies.getAll': async (x, [{ url, name, domain, path, secure, session } = {}]) => {
    needs(x, 'cookies');
    const all = await invoke('extension_cookies', { id: x.id, url: url ? cookieUrl(x, url) : null }),
      d = domain?.replace(/^\./, ''),
      same = (a, b) => a === undefined || a === b;
    return all
      .filter(
        (c) =>
          jarFor(x, new URL(`https://${c.domain}/`)) &&
          same(name, c.name) &&
          same(path, c.path) &&
          same(secure, c.secure) &&
          same(session, !c.expires) &&
          (!d || c.domain === d || c.domain.endsWith(`.${d}`)),
      )
      .map(cookieSeen);
  },
  'cookies.set': async (x, [{ url, name = '', value = '', expirationDate } = {}]) => {
    const c = await invoke('extension_cookie_set', {
      id: x.id,
      url: cookieUrl(x, url),
      name,
      value: String(value),
      expires: expirationDate ? Math.round(expirationDate) : null,
    });
    return c && cookieSeen(c);
  },
  'cookies.remove': async (x, [{ url, name = '' } = {}]) => {
    await invoke('extension_cookie_set', { id: x.id, url: cookieUrl(x, url), name, value: null, expires: null });
    return { url, name, storeId: 'firefox-default' };
  },
  'search.search': async (x, [{ query = '' } = {}]) => {
    needs(x, 'search');
    const u = new URL(
      `${wikiOrigin(tabs.list.find((t) => t.id === tabs.active)?.wiki ?? '')}/w/index.php?title=Special:Search`,
    );
    u.searchParams.set('search', String(query));
    await call('open_web', { url: u.href });
  },
  'search.query': (x, [{ text } = {}]) => API['search.search'](x, [{ query: text }]),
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
  'theme.getCurrent': async (x) => {
    needs(x, 'theme');
    return THEME;
  },
  'sidebarAction.open': async (x) => {
    if (x.page.sidebar) setSidebar(x, true);
  },
  'sidebarAction.close': async (x) => {
    if (sidebar.id === x.id) setSidebar(x, false);
  },
  'sidebarAction.toggle': async (x) => {
    if (x.page.sidebar) setSidebar(x, sidebar.id !== x.id);
  },
  'sidebarAction.isOpen': async (x) => sidebar.id === x.id,
  'sidebarAction.setTitle': async (x, [{ title } = {}]) =>
    setPanel(x, 'title', title ? String(title).slice(0, 200) : null),
  'sidebarAction.getTitle': async (x) => panelOf(x).title,
  'sidebarAction.setIcon': async (x, [{ icon } = {}]) => setPanel(x, 'icon', iconOf(icon)),
  'sidebarAction.setPanel': async (x, [{ panel } = {}]) =>
    setPanel(x, 'popup', panel ? fileOf(String(panel).replace(pageAddress(x), '')) : null),
  'sidebarAction.getPanel': async (x) => pageAddress(x, panelOf(x).popup),
  'tabs.create': (x, [props = {}], f) => openTab(props, f.tab, x),
  'tabs.sendMessage': (x, [id, message]) => {
    const [to, rest] = inTab(x, id);
    // Such as "the settings changed": that is also for the others, but their answer does not count.
    if (rest.length) deliver(x, rest, message, { id: x.id }).catch(() => {});
    return deliver(x, to, message, { id: x.id });
  },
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
  'notifications.create': async (x, [n = {}, id = ''], f) => {
    needs(x, 'notifications');
    if (f.quiet?.()) return id;
    const text = [n.title ?? x.name, n.message].filter(Boolean).join(': ').slice(0, 300);
    setTimeout(() => say(text), 150);
    return id;
  },
  // A change on the watchlist is not a tab of its own.
  'window.close': async (x, _, f) => {
    if (f.view === 'dialog') shown.page = null;
    else if (f.view === 'sidebar') setSidebar(x, false);
    else if (f.view === 'tab') closetab(f.tab);
    else if (f.kind === 'content' && !f.act) closetab(f.tab);
  },
  'permissions.contains': async (x, [p = {}]) =>
    (p.permissions ?? []).every((n) => has(x, n === 'menus' ? 'contextMenus' : n)) &&
    (p.origins ?? []).every((o) => x.page.hosts.includes(o) || x.page.hosts.includes('<all_urls>')),
  'permissions.getAll': async (x) => ({ permissions: x.permissions, origins: x.page.hosts }),
  'bookmarks.create': missing('WikiManitas has no bookmarks.'),
  'bookmarks.getTree': async () => [{ id: '', title: '', children: [] }],
  'downloads.download': missing('Extensions cannot download files in WikiManitas.'),
};
/** A background starts. Before its scripts say anything: many make their menu right away. */
async function begins(x) {
  const d = await storage(x),
    first = d.version !== x.version;
  // It starts again, so its button is as it was in the beginning.
  delete buttons[x.id];
  delete sidebar.set[x.id];
  // A new version makes its menu again, and Manifest V2 does so every time.
  listed[x.id] = first || x.page.generation === 2 ? [] : plain(d.menu);
  if (first) {
    d.menu = [];
    d.scripts = { user: [], content: [] };
  }
}
async function ready(w, f) {
  f.ready = true;
  if (f.kind === 'background') {
    const [x] = f.xs,
      d = await storage(x),
      first = d.version !== x.version;
    const event = first
      ? ['runtime.onInstalled', [{ reason: d.version ? 'update' : 'install', previousVersion: d.version }]]
      : ['runtime.onStartup', []];
    // As in a browser: the first time, the panel is there right away.
    if (!d.version && x.page.sidebar) setSidebar(x, true);
    if (first) {
      d.version = x.version;
      await save(x, d);
    }
    offer();
    send(w, { wikimanitas: x.page.slot, event: event[0], args: event[1] });
  }
  for (const go of f.queue.splice(0)) go();
  const inTab = f.view === 'tab' && tabs.list.find((y) => y.id === f.tab);
  if (inTab) arrived(f.xs[0], inTab);
  // Now a script can go into the page: many extensions wait for this.
  if (f.kind === 'content' && !f.act) {
    offer();
    for (const x of f.xs) registered(x, f, w).catch((e) => console.error(e));
    if (f.scroll) return;
    const t = tabs.list.find((y) => y.id === f.tab);
    if (t) for (const x of f.xs) arrived(x, t);
  }
}
/** A page is there: what an extension hears about that, in the order of a browser. */
function arrived(x, t) {
  const tab = seen(x, t),
    url = tab.url,
    about = { tabId: t.id, frameId: 0, parentFrameId: -1, url: url ?? '', timeStamp: Date.now() };
  tell(x, 'tabs.onUpdated', [t.id, { status: 'loading', ...(url && { url }) }, { ...tab, status: 'loading' }]);
  const steps = has(x, 'webNavigation') ? ['onBeforeNavigate', 'onCommitted', 'onDOMContentLoaded', 'onCompleted'] : [];
  for (const n of steps) tell(x, `webNavigation.${n}`, [about]);
  tell(x, 'tabs.onUpdated', [t.id, { status: 'complete' }, tab]);
}
/** The tab that went to another place, when the tabs are still the same ones: { id, fromIndex, toIndex }. */
function moved(was, now) {
  if (was.length !== now.length || was.every((id, n) => id === now[n])) return null;
  const rest = (list, id) => String(list.filter((y) => y !== id)),
    id = now.find((y) => rest(was, y) === rest(now, y));
  return id === undefined || !was.includes(id) ? null : { id, fromIndex: was.indexOf(id), toIndex: now.indexOf(id) };
}
// The tabs as they were, to tell extensions what changed.
let before = new Map(),
  was = 0;
$effect.root(() => {
  $effect(() => {
    const now = new Map(tabs.list.map((t) => [t.id, { name: t.name, url: urlOf(t), icon: tabIcon(t) }])),
      on = tabs.active;
    untrack(() => {
      const news = [];
      for (const id of before.keys())
        if (!now.has(id)) {
          news.push(['tabs.onRemoved', () => [id, { windowId: 1, isWindowClosing: false }]]);
          for (const b of Object.values(buttons)) delete b.tabs[id];
        }
      for (const [id, t] of now) {
        const old = before.get(id),
          tab = (x) =>
            seen(
              x,
              tabs.list.find((y) => y.id === id),
            );
        if (!old) news.push(['tabs.onCreated', (x) => [tab(x)]]);
        else if (old.name !== t.name || old.url !== t.url || old.icon !== t.icon)
          news.push([
            'tabs.onUpdated',
            (x) => {
              const s = tab(x);
              return [
                id,
                {
                  ...(old.name !== t.name && s.title !== undefined && { title: s.title }),
                  ...(old.url !== t.url && s.url !== undefined && { url: s.url }),
                  ...(old.icon !== t.icon && s.favIconUrl !== undefined && { favIconUrl: s.favIconUrl }),
                },
                s,
              ];
            },
          ]);
      }
      const order = moved([...before.keys()], [...now.keys()]);
      if (order)
        news.push([
          'tabs.onMoved',
          () => [order.id, { windowId: 1, fromIndex: order.fromIndex, toIndex: order.toIndex }],
        ]);
      if (on !== was) {
        accessed.set(was, Date.now());
        accessed.set(on, Date.now());
        const previousTabId = was;
        news.push(['tabs.onActivated', () => [{ tabId: on, windowId: 1, previousTabId }]]);
      }
      // The first time there is nothing to compare with.
      if (before.size) for (const x of withBackground()) for (const [event, args] of news) tell(x, event, args(x));
      before = now;
      was = on;
    });
  });
});
addEventListener('message', async (e) => {
  const m = e.data;
  if (typeof m?.wikimanitas !== 'number') return;
  const f = frames.get(e.source) ?? inside(e.source, m.wikimanitas);
  if (!f) return;
  if (m.press) {
    dispatchEvent(new Event('framepress'));
    return;
  }
  // The keys of the app itself come first, as elsewhere.
  if (m.keys) {
    if (dispatchEvent(new CustomEvent('framekey', { detail: m.keys, cancelable: true }))) shortcut(m.keys);
    return;
  }
  // The frame around a page itself.
  if (m.wikimanitas === 0) {
    if (f.kind !== 'content') return;
    if (m.hello) f.hello();
    else if (m.ready) ready(e.source, f);
    else if (m.ran) {
      const a = answers.get(m.ran);
      if (!a || a.to !== e.source || a.slot !== 0) return;
      answers.delete(m.ran);
      if (m.error === undefined) a.good(m.value);
      else a.bad(String(m.error));
    } else if (m.scroll) f.scroll?.(m.scroll);
    else if (typeof m.act === 'string') f.act?.(m.act);
    else if (f.act && /[?&]diff=next$/.test(m.click)) f.act('next');
    else if (typeof m.click === 'string' && !m.ctrl && templateLink(m.click, wikiOrigin(f.wiki)))
      putOnTop(templateLink(m.click, wikiOrigin(f.wiki)), f.wiki);
    else if (typeof m.click === 'string') followTo(previewTarget(m.click, wikiOrigin(f.wiki)), f.wiki, !!m.ctrl);
    else if (typeof m.menu === 'string') {
      const to = m.menu ? previewTarget(m.menu, wikiOrigin(f.wiki)) : null,
        r = f.element.getBoundingClientRect(),
        text = String(m.text ?? '');
      const link = to?.title || to?.url ? new URL(m.menu, f.url).href : '',
        info = {
          pageUrl: f.url,
          frameId: 0,
          editable: !!m.editable,
          targetElementId: m.target,
          ...(link && { linkUrl: link, linkText: m.linkText }),
          ...(text && { selectionText: text }),
          ...(m.image ? { srcUrl: m.image, mediaType: 'image' } : m.media),
        };
      const detail = menuFor(() => itemsIn(f), f, [].concat(m.on ?? []), info, {
        link: link ? { ...to, wiki: f.wiki } : null,
        copy: text,
        label: f.element.title,
        from: f.element,
        x: r.left + Number(m.x),
        y: r.top + Number(m.y),
      });
      if (link || text || detail.items.length) dispatchEvent(new CustomEvent('previewlink', { detail }));
      else menuClosed();
    }
    return;
  }
  const x = f.xs.find((y) => y.page.slot === m.wikimanitas);
  if (!x) return;
  if (m.answer) {
    const a = answers.get(m.answer);
    if (!a || a.to !== e.source || a.slot !== x.page.slot) return;
    answers.delete(m.answer);
    if (m.error === undefined) a.good(m.value);
    else a.bad(String(m.error));
  } else if (m.port) onPort(x, m, f, e.source);
  else if (typeof m.at === 'string') {
    // After loading again, messages wait until its scripts are there.
    if (m.hello) f.ready = false;
    if (f.kind === 'options') f.url = pageAddress(x, m.at);
    const t = f.view === 'tab' && tabs.list.find((y) => y.id === f.tab);
    if (t && t.s.path !== m.at) t.s.path = m.at;
    const title = String(m.title ?? '')
      .trim()
      .slice(0, 200);
    if (t && title && t.name !== title) t.name = title;
  } else if (m.over) {
    if (f.kind === 'options') insteadMenu(x, f, m);
  } else if (Array.isArray(m.size)) {
    if (f.view === 'dialog' && shown.page?.popup) shown.page.size = m.size.map((n) => Math.ceil(Number(n) || 0));
  } else if (m.ready) ready(e.source, f).catch((err) => console.error(err));
  else if (m.call) {
    const reply = (r) => {
      if (frames.has(e.source)) send(e.source, { wikimanitas: x.page.slot, reply: m.id, ...r });
    };
    try {
      if (!Object.hasOwn(API, m.call)) throw new Error(`WikiManitas does not have ${m.call}`);
      if (m.call.startsWith('storage.')) needs(x, 'storage');
      if (starting.has(e.source)) await starting.get(e.source);
      const value = await API[m.call](x, m.args ?? [], f, e.source);
      reply({ value: plain(value) });
    } catch (err) {
      reply({ error: String(err?.message ?? err) });
    }
  }
});
