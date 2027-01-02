// The numbers of the core per week, ready for the chart and the table. A cell is { week, wiki, kind, state, n }.
/** In this order, which is also the order of the colours. "other" is what you did outside the app. */
export const KINDS = ['hand', 'task', 'five', 'sentence', 'vandalism', 'translation', 'wikidata', 'other'];
export const STATES = ['there', 'others', 'own', 'open'];
/** More wikis than this become one: "other". */
const WIKIS = 5;
const sum = (cells) => cells.reduce((n, c) => n + c.n, 0);

/** The Mondays of the last weeks, the oldest first. */
export function weeksUntil(monday, many) {
  const end = Date.parse(`${monday}T00:00:00Z`);
  return Array.from({ length: many }, (_, i) => new Date(end - (many - 1 - i) * 7 * 864e5).toISOString().slice(0, 10));
}
/** What a cell counts for. An edit that is gone with its page is not known either. */
const part = (c, by, big) =>
  by === 'state'
    ? STATES.includes(c.state)
      ? c.state
      : 'open'
    : by === 'wiki'
      ? big.includes(c.wiki)
        ? c.wiki
        : 'other'
      : c.kind;
/** The largest wikis of all weeks, so that another period does not change their colours. */
function largest(cells) {
  const n = new Map();
  for (const c of cells) n.set(c.wiki, (n.get(c.wiki) ?? 0) + c.n);
  return [...n]
    .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
    .map(([wiki]) => wiki)
    .slice(0, WIKIS);
}
/**
 * `parts`: what is counted, with the number of its colour. One without edits in these weeks is left out, and the others keep their colour.
 * `rows`: per week a number for each part, and the total.
 */
export function arrange(cells, by, weeks) {
  const big = by === 'wiki' ? largest(cells) : [];
  const all = by === 'state' ? STATES : by === 'wiki' ? [...big, 'other'] : KINDS;
  const here = cells.filter((c) => weeks.includes(c.week));
  const count = (list, key) => sum(list.filter((c) => part(c, by, big) === key));
  const parts = all
    .map((key, colour) => ({ key, colour: ['other', 'open'].includes(key) ? 'rest' : colour, n: count(here, key) }))
    .filter((p) => p.n);
  const rows = weeks.map((week) => {
    const own = here.filter((c) => c.week === week);
    return { week, parts: parts.map((p) => count(own, p.key)), total: sum(own) };
  });
  return { parts, rows, total: sum(here) };
}
/** Whole numbers for the lines of the chart, from 0 to at least `most`. */
export function ticks(most) {
  if (most <= 2) return [0, 1, 2].slice(0, Math.max(most, 1) + 1);
  const p = 10 ** Math.floor(Math.log10(most / 2));
  const step = [1, 2, 3, 4, 5, 10].map((x) => x * p).find((s) => s * 2 >= most);
  return [0, step, step * 2];
}
