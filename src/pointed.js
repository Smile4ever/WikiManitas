// Which points of an article the edits of the AI took care of. No Svelte here, so that node can test it.
/** What makes a point the same in the editor, in the list of articles and in a conversation. */
export const pointKey = ({ kind, text, quote }) => JSON.stringify([kind, text, quote ?? '']);
/** The list of points after what the AI changed in it. `given` is the list as the AI got it, whose numbers begin at 1. */
export function changedPoints(points, given, { done = [], reopen = [], add = [] }) {
  const keys = (numbers) => new Set(numbers.map((n) => given[n - 1]).filter(Boolean).map(pointKey));
  const [yes, no] = [keys(done), keys(reopen)];
  const out = points.map((p) => (yes.has(pointKey(p)) ? { ...p, ready: true } : no.has(pointKey(p)) ? { ...p, ready: false } : p));
  const added = add.map((p) => ({ kind: 'chat', ai: true, help: '', ...p })).filter((p) => !out.some((x) => pointKey(x) === pointKey(p)));
  return [...out, ...added];
}
/** Do these two pieces of the same text share a part? Either one can begin before the other. */
function overlap(a, b) {
  if (!a || !b) return false;
  if (a.includes(b) || b.includes(a)) return true;
  for (let n = Math.min(a.length, b.length) - 1; n >= 12; n--) if (a.endsWith(b.slice(0, n)) || b.endsWith(a.slice(0, n))) return true;
  return false;
}
/** Per point that was put to the AI: is it dealt with? That is when you applied an edit for it and none is still waiting. The last answer counts. */
export function dealtWith(turns) {
  const out = {};
  for (const { points = [], edits } of turns) for (const p of points) {
    // The AI can say which point an edit is for.
    const key = pointKey(p), named = edits.some((e) => e.point);
    const own = edits.filter((e) => (e.point ? e.point === key : (points.length === 1 && !named) || overlap(e.old, p.quote)));
    if (own.length) out[key] = own.some((e) => e.state === 'applied') && own.every((e) => e.state !== 'open');
  }
  return out;
}
