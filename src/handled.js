// What you took out of "Continue" on the start screen. Nothing is deleted; it only comes back when something changes.
// Each entry has `n`, how much waits there, and `mark`, which is different after you worked on it.

const HANDLED = 'handled';
/** What you took away, for each wiki. */
export const stored = () => {
  try {
    return JSON.parse(localStorage.getItem(HANDLED)) ?? {};
  } catch {
    return {};
  }
};
export const store = (all) => localStorage.setItem(HANDLED, JSON.stringify(all));
/** Is this entry still as it was, or less? */
export const isHandled = (seen, { n = 0, mark = '' }) => !!seen && seen.mark === mark && n <= seen.n;
/** Brings the list up to date: what you dealt with elsewhere counts as new when it comes back. `known` says for which keys the entries were fetched. */
export function settle(list, entries, known) {
  const next = {};
  for (const [key, seen] of Object.entries(list)) {
    const e = entries.find((x) => x.key === key);
    if (e ? isHandled(seen, e) : !known(key)) next[key] = e ? { ...seen, n: Math.min(seen.n, e.n ?? 0) } : seen;
  }
  return next;
}
