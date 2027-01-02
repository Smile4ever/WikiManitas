import { diff } from './diff.js';
const CONTEXT = 2;

const words = (t) => {
  const m = new Map();
  for (const w of t.match(/[\p{L}\p{N}]+|[^\s\p{L}\p{N}]/gu) ?? []) m.set(w, (m.get(w) ?? 0) + 1);
  return m;
};
/** How much two lines have in common, from 0 to 1. */
function alike(a, b) {
  let [same, all] = [0, 0];
  for (const [w, n] of a) {
    same += Math.min(n, b.get(w) ?? 0);
    all += n;
  }
  for (const n of b.values()) all += n;
  return all ? (2 * same) / all : 0;
}
/** Pairs the removed lines with the new lines they became, in order: [old or undefined, new or undefined]. */
function pairs(x, y) {
  const inOrder = (p, q) =>
    p.length === q.length
      ? p.map((t, k) => [t, q[k]])
      : [...p.map((t) => [t, undefined]), ...q.map((t) => [undefined, t])];
  if (x.length === y.length && x.length === 1) return [[x[0], y[0]]];
  if (!x.length || !y.length || x.length * y.length > 40000)
    return x.length && y.length
      ? Array.from({ length: Math.max(x.length, y.length) }, (_, k) => [x[k], y[k]])
      : inOrder(x, y);
  const [p, q] = [x.map(words), y.map(words)],
    w = y.length + 1;
  const score = p.map((a) =>
    q.map((b) => {
      const s = alike(a, b);
      return s >= 0.4 ? s : 0;
    }),
  );
  const L = new Float64Array((x.length + 1) * w);
  for (let i = x.length - 1; i >= 0; i--)
    for (let j = y.length - 1; j >= 0; j--)
      L[i * w + j] = Math.max(
        L[(i + 1) * w + j],
        L[i * w + j + 1],
        score[i][j] ? score[i][j] + L[(i + 1) * w + j + 1] : 0,
      );
  const out = [];
  let i = 0,
    j = 0,
    fi = 0,
    fj = 0;
  while (i < x.length && j < y.length) {
    if (score[i][j] && L[i * w + j] === score[i][j] + L[(i + 1) * w + j + 1]) {
      out.push(...inOrder(x.slice(fi, i), y.slice(fj, j)), [x[i++], y[j++]]);
      fi = i;
      fj = j;
    } else if (L[i * w + j] === L[(i + 1) * w + j]) i++;
    else j++;
  }
  return [...out, ...inOrder(x.slice(fi), y.slice(fj))];
}

/** The lines of both texts in order: ['=', line], ['-', line] or ['+', line]. */
export function lineOps(old, updated) {
  const a = old.split('\n'),
    b = updated.split('\n');
  let s = 0,
    ea = a.length,
    eb = b.length;
  while (s < ea && s < eb && a[s] === b[s]) s++;
  while (ea > s && eb > s && a[ea - 1] === b[eb - 1]) {
    ea--;
    eb--;
  }
  const x = a.slice(s, ea),
    y = b.slice(s, eb),
    ops = [];
  if (x.length * y.length > 6e6) {
    x.forEach((t) => ops.push(['-', t]));
    y.forEach((t) => ops.push(['+', t]));
  } else {
    const w = y.length + 1,
      L = new Uint16Array((x.length + 1) * w);
    for (let i = x.length - 1; i >= 0; i--)
      for (let j = y.length - 1; j >= 0; j--)
        L[i * w + j] = x[i] === y[j] ? L[(i + 1) * w + j + 1] + 1 : Math.max(L[(i + 1) * w + j], L[i * w + j + 1]);
    let i = 0,
      j = 0;
    while (i < x.length || j < y.length) {
      if (i < x.length && j < y.length && x[i] === y[j]) {
        ops.push(['=', x[i++]]);
        j++;
      } else if (j >= y.length || (i < x.length && L[(i + 1) * w + j] >= L[i * w + j + 1])) ops.push(['-', x[i++]]);
      else ops.push(['+', y[j++]]);
    }
  }
  return [...a.slice(0, s).map((t) => ['=', t]), ...ops, ...a.slice(ea).map((t) => ['=', t])];
}
/** The first line of a redirect, in any language: "#REDIRECT [[Coffee]]". */
const redirects = (t) => /^\s*#\s?[\p{L}\p{M}_-]+\s*:?\s*\[\[[^\]]+\]\]/u.test(t ?? '');
/** Compares lines; returns blocks of equal, changed, removed and new lines. */
export function pagediff(old, updated) {
  const all = lineOps(old, updated);
  const rows = [];
  // `nr` counts lines in the old text, `at` in the new one (from zero).
  let nr = 1,
    at_ = 0;
  for (let i = 0; i < all.length;) {
    if (all[i][0] === '=') {
      rows.push({ kind: '=', nr: nr++, at: at_++, t: all[i++][1] });
      continue;
    }
    const dropped = [],
      at = [];
    while (i < all.length && all[i][0] !== '=') {
      (all[i][0] === '-' ? dropped : at).push(all[i][1]);
      i++;
    }
    // A redirect that became an article, or the other way around: next to each other at the top, and not next to a line
    // somewhere in the article that happens to have the same link.
    if (nr === 1 && at_ === 0 && dropped.length && at.length && redirects(dropped[0]) !== redirects(at[0])) {
      const [was, now] = [dropped.shift(), at.shift()];
      rows.push({
        kind: '~',
        nr: nr++,
        at: at_++,
        old: [{ t: was, w: true, n: 0 }],
        updated: [{ t: now, w: true, n: 0 }],
        changes: [{ old: was, updated: now }],
      });
    }
    for (const [was, now] of pairs(dropped, at)) {
      if (was !== undefined && now !== undefined) rows.push({ kind: '~', nr: nr++, at: at_++, ...diff(was, now) });
      else if (was !== undefined) rows.push({ kind: '-', nr: nr++, at: at_, old: [{ t: was, w: true }], updated: [] });
      else rows.push({ kind: '+', nr: null, at: at_++, old: [], updated: [{ t: now, w: true }] });
    }
  }
  // Only show the surroundings of changes.
  const show = new Set();
  rows.forEach((r, i) => {
    if (r.kind !== '=') for (let k = i - CONTEXT; k <= i + CONTEXT; k++) show.add(k);
  });
  const out = [];
  let hole = false;
  rows.forEach((r, i) => {
    if (show.has(i)) {
      if (hole && out.length) out.push({ kind: '…' });
      out.push(r);
      hole = false;
    } else hole = true;
  });
  return out;
}
