// Haalt bij het bouwen alle zichtbare teksten uit de Svelte-schermen en leidt ze langs de vertaalfunctie.
// De Nederlandse tekst is de sleutel, dus in de code schrijf je gewoon Nederlands.
import { parse } from 'svelte/compiler';
import MagicString from 'magic-string';
import { walk } from 'zimmerframe';

const ATTR = new Set(['placeholder', 'title', 'aria-label', 'label', 'kop']);
// Argumenten van deze functies zijn opdrachten of zoektermen, geen zichtbare tekst. nl() markeert tekst voor Wikipedia.
const STIL = new Set(['nl', 'invoke', 'doe', 'voerUit', 'lang', 'open', 'listen', 'querySelector', 'querySelectorAll', 'includes', 'startsWith', 'endsWith', 'split', 'join', 'replace', 'test', 'exec', 'match', 'letter', 'toets', 'link', 'toLocaleString', 'toLocaleDateString', 'toLocaleTimeString', 'execCommand', 'getElementById']);
const TOETS = /^(Enter|Escape|Tab|F\d+|Arrow\w+|INPUT.*|Ctrl\+.*|Alt\+.*|[A-Z])$/;
// Losse woorden zonder hoofdletter die toch in een zin belanden.
const WOORD = new Set(["pagina's", 'pagina', 'sectie', 'secties', 'doorverwijslink', 'doorverwijslinks', 'geen', ' (proef)', ' (cosmetisch)', ', nakijken', ', teruggedraaid', 'geen samenvatting']);
export const isTaal = (s) => {
  const k = s.trim();
  if (!/\p{L}{2}/u.test(k) || TOETS.test(k) || /^[A-Z][a-z]+(pages|Redirects)$|\{\{|^nlwiki-/.test(k) || /^(https?:|<|\.|#|%%|P\d+)/.test(k) || /[{};]\s*\w+\s*[:{]/.test(k)) return false;
  return /^\p{Lu}\p{Ll}+|^AI-\p{Ll}/u.test(k) || (/\p{L}{2,}\s+\S*\p{L}/u.test(k) && !/^[a-z-]+(\s[a-z-]+)*$/.test(k)) || / (van|de|het|een|en|om|met|als|zijn|staan|klaar|die) /.test(k);
};
export const sleutels = new Map();
const naam = (c) => c?.type === 'Identifier' ? c.name : c?.type === 'MemberExpression' && !c.computed ? c.property.name : '';

/** Vervangt taal in een stuk code; geeft de nieuwe code terug. */
function code(bron, node, bestand) {
  const w = [];
  const neem = (k) => { if (!sleutels.has(k)) sleutels.set(k, bestand); return JSON.stringify(k); };
  walk(node, null, {
    CallExpression(n, { next, visit }) {
      if (naam(n.callee) === 'nl') return;
      if (!STIL.has(naam(n.callee))) return next();
      visit(n.callee);
      n.arguments.forEach((a) => { if (!['Literal', 'TemplateLiteral'].includes(a.type)) visit(a); });
    },
    ImportDeclaration() {}, TaggedTemplateExpression() {},
    BinaryExpression(n, { next }) { if (!/^[!=]==?$/.test(n.operator)) next(); else [n.left, n.right].forEach(() => {}); },
    Property(n, { visit }) { visit(n.value); if (n.computed) visit(n.key); },
    MemberExpression(n, { visit }) { visit(n.object); if (n.computed && n.property.type !== 'Literal') visit(n.property); },
    Literal(n, { path }) { if (typeof n.value === 'string' && (isTaal(n.value) || (WOORD.has(n.value) && ['ConditionalExpression', 'LogicalExpression'].includes(path.at(-1)?.type)))) w.push([n.start, n.end, `_t(${neem(n.value)})`]); },
    TemplateLiteral(n, { next }) {
      const k = n.quasis.map((q, i) => q.value.cooked + (i < n.expressions.length ? `{${i}}` : '')).join('');
      const kaal = k.replace(/\{\d+\}/g, ' ');
      if (!isTaal(kaal) && !/\p{L}{3,} \p{L}{2,}|\p{L}{4,}\.|^, \p{L}{4,}:/u.test(kaal) || /<style|\[\[/.test(k)) return next();
      const ex = n.expressions.map((e) => code(bron, e, bestand));
      w.push([n.start, n.end, `_t(${neem(k)}${ex.map((e) => `, ${e}`).join('')})`]);
    },
  });
  w.sort((a, b) => b[0] - a[0]);
  let uit = bron.slice(node.start, node.end);
  for (const [a, b, s] of w) uit = uit.slice(0, a - node.start) + s + uit.slice(b - node.start);
  return uit;
}

export function vertaal(content, bestand) {
  const ast = parse(content, { modern: true });
  const m = new MagicString(content);
  const neem = (k) => { if (!sleutels.has(k)) sleutels.set(k, bestand); return JSON.stringify(k); };
  let gebruikt = false;
  const zet = (a, b, s) => { if (content.slice(a, b) !== s) { m.overwrite(a, b, s); if (s.includes('_t(')) gebruikt = true; } };
  const expr = (n) => zet(n.start, n.end, code(content, n, bestand));
  /** Een reeks van tekst en {expressies} is samen één zin, zodat een vertaling de volgorde mag wijzigen. */
  function reeks(ns) {
    const tekst = ns.map((n) => (n.type === 'Text' ? n.data : '')).join(' ');
    if (!/\p{L}{2}/u.test(tekst)) { ns.forEach((n) => n.type === 'ExpressionTag' && expr(n.expression)); return; }
    let i = 0; const ex = [];
    const k = ns.map((n) => (n.type === 'Text' ? n.data : (ex.push(code(content, n.expression, bestand)), `{${i++}}`))).join('');
    const rauw = content.slice(ns[0].start, ns.at(-1).end);
    const voor = ns[0].type === 'Text' ? /^\s*/.exec(rauw)[0] : '', na = ns.at(-1).type === 'Text' ? /\s*$/.exec(rauw)[0] : '';
    zet(ns[0].start, ns.at(-1).end, `${voor}{_t(${neem(k.trim().replace(/\s+/g, ' '))}${ex.map((e) => `, ${e}`).join('')})}${na}`);
  }
  function fragment(f) {
    let r = [];
    const klaar = () => { if (r.length) reeks(r); r = []; };
    for (const n of f.nodes) {
      if (n.type === 'Text' || n.type === 'ExpressionTag') r.push(n);
      else { klaar(); knoop(n); }
    }
    klaar();
  }
  function knoop(n) {
    if (n.type === 'RenderTag') return expr(n.expression);
    if (n.type === 'Comment' || n.name === 'style' || n.name === 'script') return;
    for (const a of n.attributes ?? []) {
      if (a.type === 'Attribute') {
        const v = a.value;
        if (v === true) continue;
        if (!Array.isArray(v)) { if (ATTR.has(a.name) || a.name.startsWith('on') || n.type === 'Component') expr(v.expression); continue; }
        if (!ATTR.has(a.name)) continue;
        const t = v.map((x) => (x.type === 'Text' ? x.data : ' ')).join('');
        if (!isTaal(t) && !/\p{L}{3}/u.test(t) || /^https?:|^%%|^P\d/.test(t)) continue;
        let i = 0; const ex = [];
        const k = v.map((x) => (x.type === 'Text' ? x.data : (ex.push(code(content, x.expression, bestand)), `{${i++}}`))).join('');
        zet(a.start, a.end, `${a.name}={_t(${neem(k)}${ex.map((e) => `, ${e}`).join('')})}`);
      }
    }
    for (const s of ['test', 'expression']) if (n.type === 'EachBlock' && s === 'expression') expr(n.expression);
    for (const s of ['fragment', 'body', 'consequent', 'alternate', 'fallback', 'pending', 'then', 'catch']) if (n[s]?.nodes) fragment(n[s]);
  }
  fragment(ast.fragment);
  for (const s of [ast.instance, ast.module]) if (s) {
    const p = s.content, nieuw = code(content, p, bestand);
    if (p.end > p.start) zet(p.start, p.end, nieuw);
  }
  if (gebruikt) {
    const imp = "\n  import { t as _t } from './i18n.js';";
    if (ast.instance) m.appendLeft(ast.instance.start + content.slice(ast.instance.start).indexOf('>') + 1, imp);
    else m.prepend(`<script>${imp}\n</script>\n`);
  }
  return { code: m.toString(), map: m.generateMap({ hires: true }) };
}
export const i18n = () => ({ name: 'wikimanitas-i18n', markup: ({ content, filename }) => (/[\\/]src[\\/][^\\/]+\.svelte$/.test(filename) ? vertaal(content, filename.split(/[\\/]/).pop()) : { code: content }) });
