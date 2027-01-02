// Which points of an article the edits of the AI took care of. No Svelte here, so that node can test it.
/** What makes a point the same in the editor, in the list of articles and in a conversation. */
export const pointKey = ({ kind, text, quote }) => JSON.stringify([kind, text, quote ?? '']);
/** An outdated sentence as a point in the editor. `text` and `summary` are the proposal as you have it now. */
export function sentencePoint(item, text, summary) {
  const updated = text.trim();
  return {
    kind: 'outdated',
    ai: true,
    item: item.id,
    text: item.reason || item.signal,
    quote: item.sentence,
    help: '',
    instruction:
      'Rewrite this sentence so that it does not become outdated, without adding or removing facts. If that is not possible without a new source, change nothing and say so in comment.',
    // Without a proposal of the AI, the new sentence is your own.
    ...(updated && updated !== item.sentence && { replace: updated, summary, own: !item.updated }),
  };
}
/** New points in front of those that are there already. */
export const withPoints = (points, old = []) => [
  ...points,
  ...old.filter((x) => !points.some((p) => (p.item ? p.item === x.item : pointKey(p) === pointKey(x)))),
];
/** The list of points after what the AI changed in it. `given` is the list as the AI got it, whose numbers begin at 1. */
export function changedPoints(points, given, { done = [], reopen = [], add = [] }) {
  const keys = (numbers) =>
    new Set(
      numbers
        .map((n) => given[n - 1])
        .filter(Boolean)
        .map(pointKey),
    );
  const [yes, no] = [keys(done), keys(reopen)];
  const out = points.map((p) =>
    yes.has(pointKey(p)) ? { ...p, ready: true } : no.has(pointKey(p)) ? { ...p, ready: false } : p,
  );
  const added = add
    .map((p) => ({ kind: 'chat', ai: true, help: '', ...p }))
    .filter((p) => !out.some((x) => pointKey(x) === pointKey(p)));
  return [...out, ...added];
}
/** Do these two pieces of the same text share a part? Either one can begin before the other. */
function overlap(a, b) {
  if (!a || !b) return false;
  if (a.includes(b) || b.includes(a)) return true;
  for (let n = Math.min(a.length, b.length) - 1; n >= 12; n--)
    if (a.endsWith(b.slice(0, n)) || b.endsWith(a.slice(0, n))) return true;
  return false;
}
/** Per point that was put to the AI: is it dealt with? That is when you applied an edit for it and none is still waiting. The last answer counts. */
export function dealtWith(turns) {
  const out = {};
  for (const { points = [], edits } of turns)
    for (const p of points) {
      // The AI can say which point an edit is for.
      const key = pointKey(p),
        named = edits.some((e) => e.point);
      const own = edits.filter((e) =>
        e.point ? e.point === key : (points.length === 1 && !named) || overlap(e.old, p.quote),
      );
      if (own.length) out[key] = own.some((e) => e.state === 'applied') && own.every((e) => e.state !== 'open');
    }
  return out;
}
