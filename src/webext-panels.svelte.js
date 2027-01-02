// What an extension shows itself: a page over the app or in a tab, and its panel at the side.
import { add, choose, tabs } from './tabs.svelte.js';
import { fileOf, onPages, pageAddress } from './webext-where.js';

/** The page of an extension that is open over the app: { x, path }. With `popup` it belongs to the button, and `size` is what it asks for. */
export const shown = $state({ page: null });
export function showOptions(x) {
  if (x.page.in_tab && x.page.options) showPage(x, x.page.options);
  else if (x.page.options) shown.page = { x, path: x.page.options };
}
/**
 * A page of an extension in a tab of the app. The same page has one tab, unless the extension itself asks for more.
 * @param {any} x
 * @param {string} path
 * @param {{ fresh?: boolean, active?: boolean, index?: number }} [options]
 */
export function showPage(x, path, { fresh = false, ...how } = {}) {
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
export function setSidebar(x, on) {
  sidebar.id = on ? x.id : '';
  localStorage.setItem('sidebar', sidebar.id);
}
export const panelOf = (x) => ({ ...x.page.sidebar, ...sidebar.set[x.id] });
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
/** A picture for a button, with the picture itself in the address. */
export const iconOf = (s) => {
  if (s && !(String(s).startsWith('data:image/') && s.length < 400_000)) throw new Error('This picture cannot be used');
  return s || null;
};
function setPanel(x, key, value) {
  if (!sidebar.set[x.id]) sidebar.set[x.id] = {};
  if (value === null) delete sidebar.set[x.id][key];
  else sidebar.set[x.id][key] = value;
}
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const panelsApi = {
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
};
