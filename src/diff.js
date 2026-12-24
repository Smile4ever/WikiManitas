// Word diff through the longest common subsequence.
export function diff(a, b) {
  const part = /\s+|[\p{L}\p{N}]+|[^\s\p{L}\p{N}]/gu;
  const x = a.match(part) ?? [], y = b.match(part) ?? [];
  if (x.length * y.length > 4e6) return { old: [{ t: a, w: true, n: 0 }], updated: [{ t: b, w: true, n: 0 }], changes: [{ old: a, updated: b }] };
  const L = Array.from({ length: x.length + 1 }, () => new Uint16Array(y.length + 1));
  for (let i = x.length - 1; i >= 0; i--)
    for (let j = y.length - 1; j >= 0; j--) L[i][j] = x[i] === y[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const old = [], updated = [];
  // The changes with the equal text between them, to undo one of them. `n` says which one a piece belongs to.
  const changes = [];
  const set = (r, t, w) => {
    const c = changes.at(-1);
    if (w) { if (!c || c.same) changes.push({ old: '', updated: '' }); changes.at(-1)[r === old ? 'old' : 'updated'] += t; }
    else if (r === old) { if (c?.same) c.old = c.updated += t; else changes.push({ old: t, updated: t, same: true }); }
    const n = changes.length - 1;
    r.at(-1)?.w === w && (!w || r.at(-1).n === n) ? (r.at(-1).t += t) : r.push(w ? { t, w, n } : { t, w });
  };
  let i = 0, j = 0;
  while (i < x.length || j < y.length) {
    if (i < x.length && j < y.length && x[i] === y[j]) { set(old, x[i++], false); set(updated, y[j++], false); }
    else if (j >= y.length || (i < x.length && L[i + 1][j] >= L[i][j + 1])) set(old, x[i++], true);
    else set(updated, y[j++], true);
  }
  return { old, updated, changes };
}
/** The new line without change `n`. Changes with only a space between them belong together. */
export function without(changes, n) {
  let [from, to] = [n, n];
  const blank = (i) => changes[i]?.same && !changes[i].old.trim();
  while (blank(from - 1) && changes[from - 2]) from -= 2;
  while (blank(to + 1) && changes[to + 2]) to += 2;
  return changes.map((c, i) => (i >= from && i <= to ? c.old : c.updated)).join('');
}
/** The text after undoing one row of the page difference, or one change in it. `at` is the line in the new text. */
export function undoRow(text, r, n) {
  const lines = text.split('\n');
  const was = r.old.map((d) => d.t).join('');
  if (r.kind === '~') lines[r.at] = n === undefined ? was : without(r.changes, n);
  else if (r.kind === '+') lines.splice(r.at, 1);
  else lines.splice(r.at, 0, was);
  return lines.join('\n');
}
/** A choice on a disambiguation page: usually its explanation already starts with the title. */
export const meaning = (c) => (!c.explanation ? c.title : c.explanation.startsWith(c.title) ? c.explanation : `${c.title}: ${c.explanation}`);
