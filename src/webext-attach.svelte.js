// Puts the scripts and pages of extensions in a frame, and what happens when such a frame starts and ends.
import { untrack } from 'svelte';
import { WIKI_ACCOUNT } from './extensions.svelte.js';
import { tabs } from './tabs.svelte.js';
import { stopAlarms } from './webext-alarms.js';
import { buttons } from './webext-buttons.svelte.js';
import { answers, frames, GONE, plain, send } from './webext-frames.js';
import { mediawiki } from './webext-mediawiki.js';
import { listed, offer } from './webext-menus.js';
import { setSidebar, sidebar } from './webext-panels.svelte.js';
import { leave, ports } from './webext-ports.js';
import { registered } from './webext-scripts.js';
import { save, storage } from './webext-storage.js';
import { arrived } from './webext-watch.svelte.js';
import { pageAddress } from './webext-where.js';

// The backgrounds that are starting: what they ask waits until what is left of the last time is gone.
export const starting = new Map();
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
export function inside(w, slot) {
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
/** The scripts of a frame are loaded: now they hear what they wait for. */
export async function ready(w, f) {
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
