// What extensions keep.
import { invoke } from '@tauri-apps/api/core';
import { others, send } from './webext-frames.js';

// What each extension stored, read once: { version, local, sync, session, menu }. `session` is only here, until the app closes.
export const stored = new Map();
export const storage = (x) => {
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
export const save = (x, { session, ...data }) => invoke('extension_store', { id: x.id, data });
export async function change(x, area, next) {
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
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const storageApi = {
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
};
