import { diff } from './diff.js';
const CONTEXT = 2;

/** Compares lines; returns blocks of equal, changed, removed and new lines. */
export function pagediff(old, updated) {
  const a = old.split('\n'), b = updated.split('\n');
  let s = 0, ea = a.length, eb = b.length;
  while (s < ea && s < eb && a[s] === b[s]) s++;
  while (ea > s && eb > s && a[ea - 1] === b[eb - 1]) { ea--; eb--; }
  const x = a.slice(s, ea), y = b.slice(s, eb), ops = [];
  if (x.length * y.length > 6e6) { x.forEach((t) => ops.push(['-', t])); y.forEach((t) => ops.push(['+', t])); }
  else {
    const w = y.length + 1, L = new Uint16Array((x.length + 1) * w);
    for (let i = x.length - 1; i >= 0; i--)
      for (let j = y.length - 1; j >= 0; j--) L[i * w + j] = x[i] === y[j] ? L[(i + 1) * w + j + 1] + 1 : Math.max(L[(i + 1) * w + j], L[i * w + j + 1]);
    let i = 0, j = 0;
    while (i < x.length || j < y.length) {
      if (i < x.length && j < y.length && x[i] === y[j]) { ops.push(['=', x[i++]]); j++; }
      else if (j >= y.length || (i < x.length && L[(i + 1) * w + j] >= L[i * w + j + 1])) ops.push(['-', x[i++]]);
      else ops.push(['+', y[j++]]);
    }
  }
  const all = [...a.slice(0, s).map((t) => ['=', t]), ...ops, ...a.slice(ea).map((t) => ['=', t])];
  const rows = [];
  let nr = 1;
  for (let i = 0; i < all.length; ) {
    if (all[i][0] === '=') { rows.push({ kind: '=', nr: nr++, t: all[i++][1] }); continue; }
    const dropped = [], at = [];
    while (i < all.length && all[i][0] !== '=') { (all[i][0] === '-' ? dropped : at).push(all[i][1]); i++; }
    for (let k = 0; k < Math.max(dropped.length, at.length); k++) {
      if (dropped[k] !== undefined && at[k] !== undefined) rows.push({ kind: '~', nr: nr++, ...diff(dropped[k], at[k]) });
      else if (dropped[k] !== undefined) rows.push({ kind: '-', nr: nr++, old: [{ t: dropped[k], w: true }], updated: [] });
      else rows.push({ kind: '+', nr: null, old: [], updated: [{ t: at[k], w: true }] });
    }
  }
  // Only show the surroundings of changes.
  const show = new Set();
  rows.forEach((r, i) => { if (r.kind !== '=') for (let k = i - CONTEXT; k <= i + CONTEXT; k++) show.add(k); });
  const out = [];
  let hole = false;
  rows.forEach((r, i) => { if (show.has(i)) { if (hole && out.length) out.push({ kind: '…' }); out.push(r); hole = false; } else hole = true; });
  return out;
}
