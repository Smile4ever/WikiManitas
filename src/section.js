// Editing one section: a view on a part of the text of the page. The text itself always stays whole, so that the draft,
// the difference, the checks and publishing know nothing about it. No Svelte here, so that node can test it.
import { mask } from './mask.js';

/** The headings of a page; not what looks like one in a comment, a template or <nowiki>. */
export function headings(text) {
  return [...mask(text).masked.matchAll(/^(=+)([^\n]+?)(=+)[ \t\u0002]*$/gm)]
    .map((m) => {
      const level = Math.min(m[1].length, m[3].length, 6),
        long = m[1].length + m[2].length + m[3].length;
      return {
        at: m.index,
        long,
        level,
        name: text
          .slice(m.index + level, m.index + long - level)
          .replace(/<!--[^]*?-->/g, '')
          .trim(),
      };
    })
    .filter((h) => h.name);
}
/** The sections, each with its subsections, and first the introduction, which has no name. */
export function sections(text) {
  const all = headings(text),
    first = all[0]?.at ?? 0;
  const out = all.map((h, i) => ({ ...h, until: all.slice(i + 1).find((x) => x.level <= h.level)?.at ?? text.length }));
  return text.slice(0, first).trim() ? [{ at: 0, long: 0, level: 0, name: '', until: first }, ...out] : out;
}
/** What is around a section. The blank lines at its end belong to what follows, so that the next heading always keeps its own line. */
export function cutAt(text, { at, until, name }) {
  const end = at + text.slice(at, until).trimEnd().length;
  return { name, head: text.slice(0, at), tail: text.slice(end) };
}
/** Where the section is now, or null if something changed outside it. */
export function inside(cut, text) {
  const until = text.length - (cut?.tail.length ?? 0);
  return cut && until >= cut.head.length && text.startsWith(cut.head) && text.endsWith(cut.tail)
    ? { from: cut.head.length, until }
    : null;
}
/** The smallest piece that differs: [from, until, updated]. */
export function narrow(was, is) {
  const most = Math.min(was.length, is.length);
  let [i, j] = [0, 0];
  while (i < most && was[i] === is[i]) i++;
  while (j < most - i && was.at(-1 - j) === is.at(-1 - j)) j++;
  return [i, was.length - j, is.slice(i, is.length - j)];
}
/** Places for the whole text, as places in the section. */
export function marksIn(cut, marks) {
  const part = marks && inside(cut, marks.about);
  if (!part) return undefined;
  const own = (spots) =>
    spots?.filter(([i, n]) => i >= part.from && i + n <= part.until).map(([i, n]) => [i - part.from, n]);
  return { about: marks.about.slice(part.from, part.until), found: own(marks.found), mistake: own(marks.mistake) };
}

const REF = /<ref\b[^<>]*?\bname\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'/>]+))[^<>]*?(\/?)>/gi;
/** The names of footnotes: all of them, and those with contents. */
function refs(text) {
  const all = new Set(),
    full = new Set();
  for (const m of text.matchAll(REF)) {
    const n = (m[1] ?? m[2] ?? m[3]).trim();
    all.add(n);
    if (!m[4]) full.add(n);
  }
  return { all, full };
}
/** Can a tool that only saw the section change it from `was` to `is`? Not if it takes away a footnote that is used elsewhere,
    or gives one a name that another footnote already has. */
export function fits(cut, was, is) {
  const [a, b, rest] = [refs(was), refs(is), refs(`${cut.head}\n${cut.tail}`)];
  return (
    [...a.full].every((n) => b.full.has(n) || !rest.all.has(n)) &&
    [...b.all].every((n) => a.all.has(n) || !rest.all.has(n)) &&
    [...b.full].every((n) => a.full.has(n) || !rest.full.has(n))
  );
}

const real = Symbol('field');
/** The text field of a section, for tools that know places in the whole text only. */
export function fieldAt(el, from) {
  return new Proxy(el, {
    get(t, k) {
      if (k === real) return t;
      if (k === 'selectionStart' || k === 'selectionEnd') return t[k] + from;
      if (k === 'setSelectionRange')
        return (a, b, ...more) => t.setSelectionRange(Math.max(0, a - from), Math.max(0, b - from), ...more);
      const v = t[k];
      return typeof v === 'function' ? v.bind(t) : v;
    },
    set(t, k, v) {
      t[k] = v;
      return true;
    },
  });
}
/** Are you typing in this field? */
export const typingIn = (field) => !!field && document.activeElement === (field[real] ?? field);
