import { invoke } from '@tauri-apps/api/core';
import { emit, listen } from '@tauri-apps/api/event';
import { PHONE } from './phone.js';
/** What is installed. All editors and Settings share it. */
/** `round` goes up after installing: then the frames of extensions start again. */
/** `waiting` are newer versions that may do more than what you agreed to: { id, version }. */
export const installed = $state({ list: [], round: 0, waiting: [] });
export async function refresh() {
  if (!PHONE) installed.list = await invoke('extensions');
}
/** The scripts of your own pages on a wiki are one extension: see src-tauri/src/extensions/wikiscripts.rs. */
export const WIKI_ACCOUNT = 'wiki-account@wikimanitas';
/** Fetches those scripts again, at most once an hour. */
export async function updateWikiScripts() {
  try {
    if (!PHONE && (await invoke('wikiscripts_update'))) await extensionsChanged(true);
  } catch {
    /* It tries again later. */
  }
}
/** Installs newer versions from the catalog, at most once a day, and gives the names of what was updated. */
export async function updateExtensions() {
  if (PHONE) return [];
  try {
    const { updated, waiting } = await invoke('extension_updates');
    installed.waiting = waiting;
    if (updated.length) await refresh();
    return updated;
  } catch {
    return [];
  } // It tries again later.
}
/** The catalog, kept until the app closes. `ready` of `total` are loaded; `total` is 0 while that is not known yet. */
export const catalog = $state({ list: null, error: '', ready: 0, total: 0 });
let loading = false,
  loadedAt = 0;
/** Loads the catalog, unless that was done in the last hour. The list you have stays on the screen meanwhile. */
export async function loadCatalog() {
  if (PHONE || loading || (catalog.list && Date.now() - loadedAt < 3_600_000)) return;
  loading = true;
  Object.assign(catalog, { error: '', ready: 0, total: 0 });
  let off;
  try {
    off = await listen('catalog', (e) => Object.assign(catalog, e.payload));
    catalog.list = await invoke('extension_catalog');
    loadedAt = Date.now();
  } catch (e) {
    catalog.error = String(e);
  } finally {
    off?.();
    loading = false;
  }
}
/** Commands or checks of what is switched on: [{ id, name, item }]. */
export const offered = (kind) =>
  installed.list
    .filter((x) => x.on && !x.problem)
    .flatMap((x) => x[kind].map((item) => ({ id: x.id, name: x.name, item })));
refresh().catch(() => {});
/** Switches an extension on or off, in every window. */
export async function switchExtension(id, on) {
  try {
    await invoke('extension_on', { id, on });
  } finally {
    await refresh();
    await extensionsChanged();
  }
}
/** You changed something about an extension: the other windows look too. `again` starts its frames again. */
export const extensionsChanged = (again = false) => emit('extensions-changed', again).catch((e) => console.error(e));
if (!PHONE)
  listen('extensions-changed', async (e) => {
    await refresh();
    if (e.payload) installed.round++;
  }).catch((e) => console.error(e));
