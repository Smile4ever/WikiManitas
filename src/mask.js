// Which parts of wikitext are not markup of the page itself. The mask is as long as the text, so that every place stays the same.
export const COMMENT = '\u0002',
  CODE = '\u0001',
  TEMPLATE = '\u0003',
  LINK = '\u0004';
const TAGS =
  'nowiki|pre|ref|math|chem|ce|gallery|syntaxhighlight|source|score|timeline|imagemap|hiero|poem|templatedata|templatestyles|mapframe|maplink|graph|inputbox';
const HIDDEN = new RegExp(`<!--[^]*?(?:-->|$)|<(${TAGS})\\b(?:"[^"<]*"|[^<>"])*?(?:/>|>[^]*?</\\1\\s*>)`, 'gi');
/** A tag or comment that begins here and does not end. */
export const UNCLOSED = new RegExp(`<!--|<(?:${TAGS})\\b`, 'i');

/** Covers comments, tags with contents of their own, templates and links. `ranges`: the templates and links that are in nothing else.
    The line breaks in a link stay, unless `lines` is off. */
export function mask(text, lines = true) {
  const flat = text.replace(HIDDEN, (s) => (s.startsWith('<!--') ? COMMENT : CODE).repeat(s.length));
  const open = [],
    found = [];
  for (const m of flat.matchAll(/\{{2,}|\}{2,}|\[\[|\]\]/g)) {
    let n = m[0].length,
      i = m.index;
    if (m[0][0] === '{' || m[0] === '[[') {
      open.push({ at: i, n, sign: m[0][0] });
      continue;
    }
    if (m[0] === ']]') {
      if (open.at(-1)?.sign === '[') found.push({ from: open.pop().at, until: i + 2, link: true });
      continue;
    }
    while (n >= 2) {
      const k = open.findLastIndex((o) => o.sign === '{');
      if (k < 0) break;
      // A link that was never closed.
      open.length = k + 1;
      const o = open[k],
        take = n >= 3 && o.n >= 3 ? 3 : 2;
      o.n -= take;
      n -= take;
      i += take;
      found.push({ from: o.at + o.n, until: i, link: false });
      if (o.n < 2) open.pop();
    }
  }
  found.sort((a, b) => a.from - b.from || b.until - a.until);
  const ranges = [];
  for (const r of found) if (r.from >= (ranges.at(-1)?.until ?? 0)) ranges.push(r);
  let out = '',
    last = 0;
  for (const { from, until, link } of ranges) {
    const s = flat.slice(from, until);
    out += flat.slice(last, from) + (link ? s.replace(lines ? /[^\n]/g : /[^]/g, LINK) : TEMPLATE.repeat(s.length));
    last = until;
  }
  return { masked: out + flat.slice(last), ranges };
}
