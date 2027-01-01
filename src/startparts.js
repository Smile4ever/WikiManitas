// What is on the start screen, and in which order. An item is a section, such as 'block:continue', or a button under
// "Start something new": 'part:log', 'task:<id>' for a task of your own, or 'recipe:<id>' for a ready-made one.
import { put } from './bar.js';
export const BLOCKS = ['block:continue', 'block:published', 'block:links', 'block:new'];
/** These have a place of their own on the screen, so they are only a button if you want that. */
export const ELSEWHERE = ['part:page', 'part:log', 'part:trash'];
export const isBlock = (id) => id.startsWith('block:');
/** The start screen as the app comes, with these parts of the app. */
export const usual = (kinds) => [...BLOCKS, ...kinds.map((k) => `part:${k}`).filter((id) => !ELSEWHERE.includes(id))];

/** The items. `kept` is what you made of it, empty for how it was; `off` is what you took out.
 *  What is in neither is new in this version: it comes after the one that it usually follows. */
export function arranged(kept, off, standard) {
  if (!kept.length) return standard.filter((id) => !off.includes(id));
  const list = [...new Set(kept)];
  standard.forEach((id, n) => {
    if (list.includes(id) || off.includes(id)) return;
    const before = standard.slice(0, n).findLast((x) => list.includes(x));
    list.splice(before ? list.indexOf(before) + 1 : 0, 0, id);
  });
  return list;
}
/** Moves an item one place among those of its own kind that are in view. */
export function step(list, seen, id, by) {
  const n = seen.indexOf(id);
  if (n < 0 || !seen[n + by]) return list;
  return by < 0 ? put(list, id, seen[n - 1]) : put(list, id, seen[n + 2]);
}
/** What you took out: only what would otherwise come back by itself. */
export const hidden = (list, standard) => standard.filter((id) => !list.includes(id));
