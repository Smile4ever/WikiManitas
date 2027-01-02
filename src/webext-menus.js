// What extensions add to the menus of the app.
import { fits, globs } from './pattern.js';
import { previewTarget, wikiOrigin } from './preview.js';
import { SCREEN, SHELL, needs, onPages, pageUrl, worksIn } from './webext-where.js';
import { frames, later, plain, send, tell } from './webext-frames.js';
import { seen, urlOf } from './webext-tabs.js';
import { tabs } from './tabs.svelte.js';
import { save, storage } from './webext-storage.js';

/** What each extension has for the menu of a page. */
export const listed = {};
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
export function offer() {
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
/** The menu for a right-click in a page of the wiki, with what its frame tells about the place. */
export function pageMenu(f, m) {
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
/** The menu that a page of an extension asks for in the place of the ordinary one, such as for a tab in its panel. */
export function insteadMenu(x, f, { over, x: left, y: top, target }) {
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
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const menusApi = {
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
};
