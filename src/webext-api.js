// Every function that an extension can call. Most are next to what they work on.
import { storageApi } from './webext-storage.js';
import { networkApi } from './webext-network.js';
import { missing, openApi } from './webext-open.js';
import { scriptsApi } from './webext-scripts.js';
import { alarmsApi } from './webext-alarms.js';
import { buttonsApi } from './webext-buttons.svelte.js';
import { menusApi } from './webext-menus.js';
import { panelsApi, showOptions } from './webext-panels.svelte.js';
import { deliver, inTab, others } from './webext-frames.js';
import { senderOf } from './webext-tabs.js';
import { has, needs } from './webext-where.js';
import { say } from './shared.svelte.js';

/** No colours, as Firefox says with its default theme. An extension then uses its own for light and dark, and the CSS that somebody
 * wrote for it counts: Tab Center Reborn puts the colours of a theme on its page in a way that wins from that CSS. */
const THEME = { colors: null, images: null, properties: null };
/** @typedef {Record<string, (x: any, args: any[], f?: any, w?: any) => any>} Calls what extensions can call: the extension, what it gives, and the frame that asks with its window */
/**
 * Every function: (extension, its arguments, the frame that asks, its window).
 * @type {Calls}
 */
export const API = {
  ...storageApi,
  ...networkApi,
  ...openApi,
  ...scriptsApi,
  ...alarmsApi,
  ...buttonsApi,
  ...menusApi,
  ...panelsApi,
  'runtime.sendMessage': (x, [message], f, w) =>
    deliver(x, others(x, ['background', 'options'], w), message, senderOf(x, f)),
  'runtime.openOptionsPage': async (x) => showOptions(x),
  'theme.getCurrent': async (x) => {
    needs(x, 'theme');
    return THEME;
  },
  'tabs.sendMessage': (x, [id, message]) => {
    const [to, rest] = inTab(x, id);
    // Such as "the settings changed": that is also for the others, but their answer does not count.
    if (rest.length) deliver(x, rest, message, { id: x.id }).catch(() => {});
    return deliver(x, to, message, { id: x.id });
  },
  'notifications.create': async (x, [n = {}, id = ''], f) => {
    needs(x, 'notifications');
    if (f.quiet?.()) return id;
    const text = [n.title ?? x.name, n.message].filter(Boolean).join(': ').slice(0, 300);
    // Closing a tab also clears the status line, so a message waits a moment.
    setTimeout(() => say(text), 150);
    return id;
  },
  'permissions.contains': async (x, [p = {}]) =>
    (p.permissions ?? []).every((n) => has(x, n === 'menus' ? 'contextMenus' : n)) &&
    (p.origins ?? []).every((o) => x.page.hosts.includes(o) || x.page.hosts.includes('<all_urls>')),
  'permissions.getAll': async (x) => ({ permissions: x.permissions, origins: x.page.hosts }),
  'bookmarks.create': missing('WikiManitas has no bookmarks.'),
  'bookmarks.getTree': async () => [{ id: '', title: '', children: [] }],
  'downloads.download': missing('Extensions cannot download files in WikiManitas.'),
};
