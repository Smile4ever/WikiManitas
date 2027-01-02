// Where you were, for Back and Forward.
/** @typedef {{ tab: number, place: string, s?: Record<string, any> }} Place a tab, and what is open in it: `s`, and `place` as text */
/** @typedef {{ list: Place[], at: number }} History `at` is where you are now; -1 is nowhere yet */
const MOST = 100;
/** @type {() => History} */
export const start = () => ({ list: [], at: -1 });
const same = (a, b) => !!a && !!b && a.tab === b.tab && a.place === b.place;

/**
 * You are at this place now. `arriving`: the tab was still opening it, so it takes the place of what was there.
 * @param {History} h
 * @param {Place} now
 * @returns {History}
 */
export function visit(h, now, arriving = false) {
  const here = h.list[h.at];
  if (same(here, now)) return h;
  if (arriving && here?.tab === now.tab) return { ...h, list: h.list.with(h.at, now) };
  // As in a browser: whoever goes somewhere else can no longer go forward.
  const list = [...h.list.slice(0, h.at + 1), now].slice(-MOST);
  return { list, at: list.length - 1 };
}
/**
 * This tab is closed, so its places are gone.
 * @param {History} h
 * @param {number} tab
 * @returns {History}
 */
export function forget(h, tab) {
  const list = [];
  let at = -1;
  h.list.forEach((x, n) => {
    if (x.tab !== tab && !same(list.at(-1), x)) list.push(x);
    if (n === h.at) at = list.length - 1;
  });
  return { list, at: Math.max(at, list.length ? 0 : -1) };
}
/**
 * The place one step back (-1) or forward (1), or nothing.
 * @type {(h: History, step: number) => Place | undefined}
 */
export const next = (h, step) => h.list[h.at + step];
