// The buttons of extensions in the bar at the top, and their shortcuts.
import { fileOf, onPages, pageAddress } from './webext-where.js';
import { iconOf, panelOf, setSidebar, shown, sidebar } from './webext-panels.svelte.js';
import { tabs } from './tabs.svelte.js';
import { tell } from './webext-frames.js';
import { seen } from './webext-tabs.js';
import { pressed } from './shortcut.js';

/** What each extension did to its button: id -> { title, badge, color, popup, off, tabs: { id: the same } }. */
export const buttons = $state({});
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
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const buttonsApi = {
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
};
