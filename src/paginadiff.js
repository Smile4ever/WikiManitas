import { diff } from './diff.js';
const CONTEXT = 2;

/** Regels vergelijken; geeft blokken met gelijke, gewijzigde, verwijderde en nieuwe regels. */
export function paginadiff(oud, nieuw) {
  const a = oud.split('\n'), b = nieuw.split('\n');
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
  const alles = [...a.slice(0, s).map((t) => ['=', t]), ...ops, ...a.slice(ea).map((t) => ['=', t])];
  const rijen = [];
  let nr = 1;
  for (let i = 0; i < alles.length; ) {
    if (alles[i][0] === '=') { rijen.push({ soort: '=', nr: nr++, t: alles[i++][1] }); continue; }
    const weg = [], bij = [];
    while (i < alles.length && alles[i][0] !== '=') { (alles[i][0] === '-' ? weg : bij).push(alles[i][1]); i++; }
    for (let k = 0; k < Math.max(weg.length, bij.length); k++) {
      if (weg[k] !== undefined && bij[k] !== undefined) rijen.push({ soort: '~', nr: nr++, ...diff(weg[k], bij[k]) });
      else if (weg[k] !== undefined) rijen.push({ soort: '-', nr: nr++, oud: [{ t: weg[k], w: true }], nieuw: [] });
      else rijen.push({ soort: '+', nr: null, oud: [], nieuw: [{ t: bij[k], w: true }] });
    }
  }
  // Alleen de omgeving van wijzigingen tonen.
  const toon = new Set();
  rijen.forEach((r, i) => { if (r.soort !== '=') for (let k = i - CONTEXT; k <= i + CONTEXT; k++) toon.add(k); });
  const uit = [];
  let gat = false;
  rijen.forEach((r, i) => { if (toon.has(i)) { if (gat && uit.length) uit.push({ soort: '…' }); uit.push(r); gat = false; } else gat = true; });
  return uit;
}
