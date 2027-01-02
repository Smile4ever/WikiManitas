import { invoke } from '@tauri-apps/api/core';
import { call, say, shared } from './shared.svelte.js';
import { open, tabs } from './tabs.svelte.js';
/** Runs a long command that gives something back. `quiet`: you did not ask for it, so it says nothing when it fails. */
export async function runLong(cmd, args, quiet = false) {
  if (shared.busy) return;
  shared.busy = true;
  shared.progress = null;
  if (!quiet) say('');
  try {
    return await invoke(cmd, args);
  } catch (e) {
    if (!quiet) say(e, true);
  } finally {
    shared.busy = false;
    shared.progress = null;
  }
}
/** Opens an article from the list in the editor, with its points next to it, unless you went to another tab in the meantime. False if it cannot be opened. */
export async function improve(row, wiki) {
  const { title, points } = row,
    from = tabs.active;
  const id = await call('single_open', { wiki, title, fresh: false, create: false });
  if (!id) return false;
  if (tabs.active !== from) return true;
  // What you ticked off in the editor stays ticked off.
  const old = tabs.list.find((t) => t.kind === 'page' && t.s.id === id)?.s.points ?? [];
  open('page', { id, points: ticked(points, old) }, title, wiki);
  return true;
}
/** The points, with those that were done already in `old` ticked off. */
export const ticked = (points, old) =>
  points.map((p) =>
    old.some((o) => o.ready && o.kind === p.kind && o.text === p.text && o.quote === p.quote)
      ? { ...p, ready: true }
      : p,
  );
/** Marks an article in the list as all right without a change, and goes to the next one that still needs a look. */
export function allRight(s, title) {
  const n = s.rows.findIndex((r) => r.title === title);
  if (n < 0) return;
  s.rows[n].fine = true;
  // After the last one, go on with what was left open earlier in the list.
  const next = [...s.rows.slice(n + 1), ...s.rows.slice(0, n)].find((r) => !r.fine && !r.reason);
  s.chosen = (next ?? s.rows[n]).title;
}
const measured = (r) => JSON.stringify(r.points.filter((p) => !p.ai).map((p) => [p.kind, p.text, p.quote]));
/** An article that was checked again. The AI was not asked again, so its points stay; "all right" stays as long as nothing else was found. */
export function checkedAgain(old, updated) {
  if (!old || updated.reason) return updated;
  return {
    ...updated,
    fine: !!old.fine && measured(old) === measured(updated),
    points: [...old.points.filter((p) => p.ai), ...updated.points],
  };
}
