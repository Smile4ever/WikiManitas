/** The text with one small improvement, or null if you did not decide yet. `choice` is the meaning you chose or the line you typed. */
export function improved(x, choice) {
  if (x.kind === 'orphan' || x.kind === 'deadlink') return x.updated;
  if (!choice?.trim()) return null;
  if (x.kind === 'markup') {
    const i = x.old.indexOf(x.line),
      line = choice.replace(/\r?\n/g, ' ').trimEnd();
    return i < 0 || line === x.line ? null : x.old.slice(0, i) + line + x.old.slice(i + x.line.length);
  }
  if (x.kind !== 'meaning') return null;
  // The same link can be in the text more than once.
  let i = -1;
  for (let n = 0; n <= x.nr; n++) if ((i = x.old.indexOf(x.raw, i + 1)) < 0) return null;
  return (
    x.old.slice(0, i) +
    (choice === x.label ? `[[${choice}]]` : `[[${choice}|${x.label}]]`) +
    x.old.slice(i + x.raw.length)
  );
}
/** The kinds there are, the easiest one first, as in five.rs. */
export const KINDS = ['description', 'meaning', 'orphan', 'deadlink', 'markup'];
/** The kinds to look for. `off` is what you switched off; one always stays. */
export function kindsOn(off) {
  const on = KINDS.filter((k) => !off.includes(k));
  return on.length ? on : [...KINDS];
}
/** What you did not decide about yet. */
export const rest = (r) => r?.list?.slice(r.nr) ?? [];
/** What is in `list` and not in `old`. */
export const added = (old, list) => list.filter((x) => !old.some((o) => o.kind === x.kind && o.title === x.title));
export const EMPTY = {
  list: null,
  nr: 0,
  done: [],
  advice: null,
  ai: false,
  marks: null,
  interrupted: false,
  subject: '',
  kinds: [],
};
/** The round of last time, with what a search that was interrupted had found; null if there is nothing. */
export function resumed(round, found) {
  if (!round?.list?.length) round = null;
  // The advice of the AI belongs to exactly this list.
  if (!found?.list?.length || (round?.advice && rest(round).length)) return round;
  const { subject = '', kinds = [], ai = false } = found;
  const r = rest(round).length
    ? { ...round, list: [...round.list, ...added(round.list, found.list)] }
    : { ...EMPTY, list: found.list };
  return { ...r, subject, kinds, ai, interrupted: rest(r).length < 5 };
}
