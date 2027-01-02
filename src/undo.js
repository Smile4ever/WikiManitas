import { diff } from './diff.js';
import { lineOps } from './pagediff.js';

/** The blocks of changed lines between two versions, each with up to two unchanged lines around it. */
function blocks(was, is) {
  const all = lineOps(was, is),
    out = [];
  for (let i = 0; i < all.length;) {
    if (all[i][0] === '=') {
      i++;
      continue;
    }
    const from = i,
      b = { removed: [], added: [] };
    while (i < all.length && all[i][0] !== '=') {
      (all[i][0] === '-' ? b.removed : b.added).push(all[i][1]);
      i++;
    }
    const near = (part) => part.map((x) => x[1]);
    // Only unchanged lines that touch the block.
    let p = from;
    while (p > 0 && from - p < 2 && all[p - 1][0] === '=') p--;
    let n = i;
    while (n < all.length && n - i < 2 && all[n][0] === '=') n++;
    out.push({ ...b, before: near(all.slice(p, from)), after: near(all.slice(i, n)) });
  }
  return out;
}
/** Where a block stands in the lines now, or -1 if that is not certain. */
function place(lines, b) {
  for (let k = 2; k >= 0; k--) {
    const before = b.before.slice(b.before.length - Math.min(k, b.before.length)),
      want = [...before, ...b.added, ...b.after.slice(0, k)];
    if (!want.some((t) => t.trim())) continue;
    const found = [];
    for (let i = 0; i + want.length <= lines.length && found.length < 2; i++)
      if (want.every((t, j) => lines[i + j] === t)) found.push(i + before.length);
    if (found.length) return found.length === 1 ? found[0] : -1;
  }
  return -1;
}
/** Takes one edit (`was` to `is`) out of the text of `now`, which can have changed since. Null if that cannot be done safely. */
export function undoEdit(now, was, is) {
  if (now === is) return was;
  const lines = now.split('\n'),
    found = [],
    pieces = [];
  for (const b of blocks(was, is)) {
    const at = place(lines, b);
    if (at >= 0) {
      found.push([at, b]);
      continue;
    }
    // The line itself changed as well: look for the changed words with the text around them.
    if (b.removed.length !== b.added.length) return null;
    b.removed.forEach((t, i) => {
      const { changes } = diff(t, b.added[i]);
      changes.forEach((c, n) => {
        if (!c.same)
          pieces.push([changes[n - 1]?.updated.slice(-30) ?? '', c, changes[n + 1]?.updated.slice(0, 30) ?? '']);
      });
    });
  }
  found.sort((x, y) => y[0] - x[0]);
  if (found.some(([at, b], i) => i && at + b.added.length > found[i - 1][0])) return null;
  for (const [at, b] of found) lines.splice(at, b.added.length, ...b.removed);
  let text = lines.join('\n');
  for (const [before, c, after] of pieces) {
    const want = before + c.updated + after,
      at = text.indexOf(want);
    if (want.trim().length < 8 || at < 0 || text.indexOf(want, at + 1) >= 0) return null;
    text = text.slice(0, at) + before + c.old + after + text.slice(at + want.length);
  }
  return text;
}
