// While building, takes all visible texts from the Svelte screens and passes them through the translation function.
// The English text is the key, so in the code you simply write English.
import { parse } from 'svelte/compiler';
import MagicString from 'magic-string';
import { walk } from 'zimmerframe';

const ATTR = new Set(['placeholder', 'title', 'aria-label', 'label', 'heading', 'yes', 'note']);
// Arguments of these functions are commands or search terms, not visible text. nl() marks text for Wikipedia, asis() text for the AI.
const SILENT = new Set(['nl', 'invoke', 'call', 'runCommand', 'runLong', 'open', 'listen', 'querySelector', 'querySelectorAll', 'includes', 'startsWith', 'endsWith', 'split', 'join', 'replace', 'test', 'exec', 'match', 'letter', 'onkey', 'link', 'toLocaleString', 'toLocaleDateString', 'toLocaleTimeString', 'execCommand', 'getElementById']);
const KEYNAME = /^(Enter|Escape|Tab|F\d+|Arrow\w+|INPUT.*|Ctrl\+.*|Alt\+.*|[A-Z])$/;
// Single words without a capital that still end up in a sentence.
const WORD = new Set(['pages', 'page', 'section', 'sections', 'none', ' (test)', ' (trial)', ' (cosmetic)', ', check', ', reverted', 'no summary', 'no subjects', 'disambiguation link', 'disambiguation links']);
export const isLanguage = (s) => {
  const k = s.trim();
  if (!/\p{L}{2}/u.test(k) || KEYNAME.test(k) || /^[A-Z][a-z]+(pages|Redirects)$|^(Wanted|Unused|Uncategorized)[a-z]+$|^(Fewestrevisions|Withoutinterwiki)$|\{\{|^nlwiki-/.test(k) || /^(https?:|<|\.|#|%%|P\d+)/.test(k) || /[{};]\s*\w+\s*[:{]/.test(k)) return false;
  return /^\p{Lu}\p{Ll}+|^AI-\p{Ll}/u.test(k) || (/\p{L}{2,}\s+\S*\p{L}/u.test(k) && !/^[a-z-]+(\s[a-z-]+)*$/.test(k)) || / (of|the|a|an|and|to|with|if|are|is|in|for|ready|that) /.test(k);
};
export const keys = new Map();
const nameOf = (c) => c?.type === 'Identifier' ? c.name : c?.type === 'MemberExpression' && !c.computed ? c.property.name : '';

/** Replaces language in a piece of code; returns the new code. */
function code(source, node, file) {
  const w = [];
  const take = (k) => { if (!keys.has(k)) keys.set(k, file); return JSON.stringify(k); };
  walk(node, null, {
    CallExpression(n, { next, visit }) {
      if (['nl', 'asis'].includes(nameOf(n.callee))) return;
      if (!SILENT.has(nameOf(n.callee))) return next();
      visit(n.callee);
      n.arguments.forEach((a) => { if (!['Literal', 'TemplateLiteral'].includes(a.type)) visit(a); });
    },
    ImportDeclaration() {}, TaggedTemplateExpression() {},
    BinaryExpression(n, { next }) { if (!/^[!=]==?$/.test(n.operator)) next(); else [n.left, n.right].forEach(() => {}); },
    Property(n, { visit }) { visit(n.value); if (n.computed) visit(n.key); },
    MemberExpression(n, { visit }) { visit(n.object); if (n.computed && n.property.type !== 'Literal') visit(n.property); },
    Literal(n, { path }) { if (typeof n.value === 'string' && (isLanguage(n.value) || (WORD.has(n.value) && ['ConditionalExpression', 'LogicalExpression'].includes(path.at(-1)?.type)))) w.push([n.start, n.end, `_t(${take(n.value)})`]); },
    TemplateLiteral(n, { next }) {
      const k = n.quasis.map((q, i) => q.value.cooked + (i < n.expressions.length ? `{${i}}` : '')).join('');
      const plain = k.replace(/\{\d+\}/g, ' ');
      if (!isLanguage(plain) && !/\p{L}{3,} \p{L}{2,}|\p{L}{4,}\.|^, \p{L}{4,}:/u.test(plain) || /<style|\[\[/.test(k)) return next();
      const ex = n.expressions.map((e) => code(source, e, file));
      w.push([n.start, n.end, `_t(${take(k)}${ex.map((e) => `, ${e}`).join('')})`]);
    },
  });
  w.sort((a, b) => b[0] - a[0]);
  let out = source.slice(node.start, node.end);
  for (const [a, b, s] of w) out = out.slice(0, a - node.start) + s + out.slice(b - node.start);
  return out;
}

export function translate(content, file) {
  const ast = parse(content, { modern: true });
  const m = new MagicString(content);
  const take = (k) => { if (!keys.has(k)) keys.set(k, file); return JSON.stringify(k); };
  let used = false;
  const put = (a, b, s) => { if (content.slice(a, b) !== s) { m.overwrite(a, b, s); if (s.includes('_t(')) used = true; } };
  const expr = (n) => put(n.start, n.end, code(content, n, file));
  /** A series of text and {expressions} is one sentence together, so that a translation may change the order. */
  function series(ns) {
    const text = ns.map((n) => (n.type === 'Text' ? n.data : '')).join(' ');
    if (!/\p{L}{2}/u.test(text)) { ns.forEach((n) => n.type === 'ExpressionTag' && expr(n.expression)); return; }
    let i = 0; const ex = [];
    const k = ns.map((n) => (n.type === 'Text' ? n.data : (ex.push(code(content, n.expression, file)), `{${i++}}`))).join('');
    const raw = content.slice(ns[0].start, ns.at(-1).end);
    const before = ns[0].type === 'Text' ? /^\s*/.exec(raw)[0] : '', after = ns.at(-1).type === 'Text' ? /\s*$/.exec(raw)[0] : '';
    put(ns[0].start, ns.at(-1).end, `${before}{_t(${take(k.trim().replace(/\s+/g, ' '))}${ex.map((e) => `, ${e}`).join('')})}${after}`);
  }
  function fragment(f) {
    let r = [];
    const finish = () => { if (r.length) series(r); r = []; };
    for (const n of f.nodes) {
      if (n.type === 'Text' || n.type === 'ExpressionTag') r.push(n);
      else { finish(); visitNode(n); }
    }
    finish();
  }
  function visitNode(n) {
    if (n.type === 'RenderTag') return expr(n.expression);
    if (n.type === 'Comment' || n.name === 'style' || n.name === 'script') return;
    for (const a of n.attributes ?? []) {
      if (a.type === 'Attribute') {
        const v = a.value;
        if (v === true) continue;
        if (!Array.isArray(v)) { if (ATTR.has(a.name) || a.name.startsWith('on') || n.type === 'Component') expr(v.expression); continue; }
        if (!ATTR.has(a.name)) continue;
        const t = v.map((x) => (x.type === 'Text' ? x.data : ' ')).join('');
        if (!isLanguage(t) && !/\p{L}{3}/u.test(t) || /^https?:|^%%|^P\d/.test(t)) continue;
        let i = 0; const ex = [];
        const k = v.map((x) => (x.type === 'Text' ? x.data : (ex.push(code(content, x.expression, file)), `{${i++}}`))).join('');
        put(a.start, a.end, `${a.name}={_t(${take(k)}${ex.map((e) => `, ${e}`).join('')})}`);
      }
    }
    for (const s of ['test', 'expression']) if (n.type === 'EachBlock' && s === 'expression') expr(n.expression);
    for (const s of ['fragment', 'body', 'consequent', 'alternate', 'fallback', 'pending', 'then', 'catch']) if (n[s]?.nodes) fragment(n[s]);
  }
  fragment(ast.fragment);
  for (const s of [ast.instance, ast.module]) if (s) {
    const p = s.content, updated = code(content, p, file);
    if (p.end > p.start) put(p.start, p.end, updated);
  }
  if (used) {
    const imp = "\n  import { t as _t } from './i18n.js';";
    if (ast.instance) m.appendLeft(ast.instance.start + content.slice(ast.instance.start).indexOf('>') + 1, imp);
    else m.prepend(`<script>${imp}\n</script>\n`);
  }
  return { code: m.toString(), map: m.generateMap({ hires: true }) };
}
export const i18n = () => ({ name: 'wikimanitas-i18n', markup: ({ content, filename }) => (/[\\/]src[\\/][^\\/]+\.svelte$/.test(filename) ? translate(content, filename.split(/[\\/]/).pop()) : { code: content }) });
