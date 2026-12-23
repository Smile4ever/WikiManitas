// Woordverschil via de langste gemeenschappelijke reeks.
export function diff(a, b) {
  const deel = /\s+|[\p{L}\p{N}]+|[^\s\p{L}\p{N}]/gu;
  const x = a.match(deel) ?? [], y = b.match(deel) ?? [];
  if (x.length * y.length > 4e6) return { oud: [{ t: a, w: true }], nieuw: [{ t: b, w: true }] };
  const L = Array.from({ length: x.length + 1 }, () => new Uint16Array(y.length + 1));
  for (let i = x.length - 1; i >= 0; i--)
    for (let j = y.length - 1; j >= 0; j--) L[i][j] = x[i] === y[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const oud = [], nieuw = [];
  const zet = (r, t, w) => (r.at(-1)?.w === w ? (r.at(-1).t += t) : r.push({ t, w }));
  let i = 0, j = 0;
  while (i < x.length || j < y.length) {
    if (i < x.length && j < y.length && x[i] === y[j]) { zet(oud, x[i++], false); zet(nieuw, y[j++], false); }
    else if (j >= y.length || (i < x.length && L[i + 1][j] >= L[i][j + 1])) zet(oud, x[i++], true);
    else zet(nieuw, y[j++], true);
  }
  return { oud, nieuw };
}
