// The edit summary the tools propose for a page. It tells what changed compared with the page on the wiki,
// not every step on the way there. Summaries end up on Wikipedia, so nothing here is translated.
const MARKERS = ['(AI-voorstel, nagekeken door mens)', '(AI-assisted, reviewed by a human)'];
export const markerIn = (s) => MARKERS.find((m) => s.includes(m));
const bare = (s) => MARKERS.reduce((t, m) => t.replace(m, ''), s).trim();
const along = (s, marker) => (marker ? `${s.slice(0, 480 - marker.length)} ${marker}` : s.slice(0, 480));

const pages = {};
/** What is known per page: the last proposal, and the proposal that belongs to each earlier text. */
export function memoOf(key, original) {
  const m = (pages[key] ??= { auto: '', cosmetic: false, original: null, states: new Map() });
  if (m.original !== original) { m.original = original; m.states = new Map([[original, { auto: '', cosmetic: false }]]); }
  return m;
}
/** A tool changed `before` into `r.text`. Returns the summary for the whole edit. */
export function afterStep(m, shown, before, what, r) {
  // What you typed yourself stays; only the mention of the AI is added.
  if (shown.trim() && shown !== m.auto) return r.summary && markerIn(r.summary) && !markerIn(shown) ? along(shown.trim(), markerIn(r.summary)) : shown;
  const now = shown.trim() ? { auto: m.auto, cosmetic: m.cosmetic } : { auto: '', cosmetic: false };
  m.states.set(before, now);
  let next;
  if (r.text === m.original) next = { auto: '', cosmetic: false };
  // The AI saw all changes so far and describes them together. This only holds if you took over all its edits.
  else if (what === 'ai' || !now.auto) next = { auto: r.summary, cosmetic: what !== 'ai' && !r.substantive };
  // Spaces and the like are not worth mentioning next to a real change.
  else if (!r.substantive) next = now;
  else next = { auto: now.cosmetic ? r.summary : along([...new Set([...bare(now.auto).split('; '), bare(r.summary)])].filter(Boolean).join('; '), markerIn(now.auto) ?? markerIn(r.summary)), cosmetic: false };
  m.states.set(r.text, next);
  Object.assign(m, next);
  return next.auto;
}
/** Back at an earlier text, for example with Ctrl+Z: the summary goes back too. */
export function atText(m, shown, text) {
  const s = m.states.get(text);
  if (!s || shown !== m.auto) return shown;
  Object.assign(m, s);
  return s.auto;
}
