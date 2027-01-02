// Which link of the wikitext is at this position? Gives { url }, { title, other } or null.
// other: a page on another wiki, such as [[:en:London]]. file: the name of an image or other file.
const EXTERNAL = /\[(https?:\/\/[^\s[\]<>"]+)[^[\]\n]*\]|https?:\/\/[^\s[\]<>"{}|]+/gi;
const PAGE = /\[\[([^[\]|{}<>\n]+)(?:\|[^[\]\n]*)?(?:\]\])?/g;

// Prefixes of other wikis: languages, and the short and long names of the sister projects.
// WP:, WT: and the German BD:, WD:, HD: and P: are short names of namespaces.
const OTHER =
  /^(?!(?:wp|wt|bd|wd|hd|p|h|t):)(?:[a-z]{1,3}|simple|(?:zh|be|nds|roa|map|bat|fiu|cbk)-[a-z-]+|commons|species|meta|wikt|wiktionary|wikisource|wikiquote|wikibooks|wikinews|wikiversity|wikivoyage|wikidata|wikipedia|wikimedia|phab|foundation|outreach|incubator|mediawikiwiki):/i;

const IMAGE = /\.(?:jpe?g|png|svg|gif|webp|tiff?|xcf)$/i;
const FILE = /\.(?:jpe?g|png|svg|gif|webp|tiff?|xcf|djvu|pdf|og[gav]|webm|mp3|wav|flac|midi?|stl)$/i;
/** A file name, with or without a namespace such as "Bestand:"; otherwise null. */
export function fileIn(s) {
  const name = s.trim().replace(/^:?[^:[\]|]+:\s*/, '');
  return FILE.test(name) && name.length < 250 && !/[#<>[\]|{}\n=/:]/.test(name)
    ? { title: `File:${name}`, file: name, image: IMAGE.test(name) }
    : null;
}
/** A bare file name, as in an infobox (| image = Name.jpg) or a gallery. */
function fileAt(line, n) {
  const from = Math.max(...['|', '=', '[', '{', '>'].map((c) => line.lastIndexOf(c, n - 1))) + 1;
  const to = line.slice(n).search(/[|\]}<]/);
  return fileIn(line.slice(from, to < 0 ? undefined : n + to));
}
/** Punctuation after a bare address belongs to the sentence, except a bracket that was opened in the address. */
export function bare(url) {
  for (;;) {
    const c = url.at(-1);
    if (/[.,;:!?'’]/.test(c) || (c === ')' && url.split(')').length > url.split('(').length)) url = url.slice(0, -1);
    else return url;
  }
}
export function linkAt(text, pos) {
  // Only the line itself: a page can be very long.
  const begin = text.lastIndexOf('\n', pos - 1) + 1,
    end = text.indexOf('\n', pos);
  const line = text.slice(begin, end < 0 ? undefined : end),
    n = pos - begin;
  const at = (m) => m.index <= n && n <= m.index + m[0].length;
  const e = [...line.matchAll(EXTERNAL)].find(at);
  if (e) return { url: e[1] ?? bare(e[0]) };
  const p = [...line.matchAll(PAGE)].find(at);
  const title = p?.[1].trim().replace(/^:/, '').split('#')[0].trim();
  const f = p ? fileIn(p[1]) : fileAt(line, n);
  if (f) return f;
  // [[#Section]] and [[/Subpage]] have no title of their own.
  return !title || title.startsWith('/') ? null : { title, other: OTHER.test(title) };
}

/** The address that a selection is about: a whole one, or a part of `under`, the link under the mouse. Not a longer piece of text. */
export function selectedUrl(text, under) {
  const s = text.trim();
  if (!s || /\s/.test(s)) return null;
  if (under?.url?.includes(s)) return { url: under.url };
  const l = /^https?:\/\//i.test(s) ? linkAt(s, 0) : null;
  return l?.url ? l : null;
}

/** The item in "Q84" or in an address of Wikidata, or an empty string. */
export const itemIn = (s) =>
  /^(?:https?:\/\/(?:www\.|m\.)?(?:m\.)?wikidata\.org\/(?:wiki\/|w\/index\.php\?title=)(?:Special:EntityPage\/)?)?(Q[1-9]\d*)(?:$|[?#&])/i
    .exec(s.trim())?.[1]
    .toUpperCase() ?? '';

/** The link under the mouse, or at the cursor when the menu was opened with the keyboard. */
export function linkUnder(e) {
  const el = e.target;
  const href = el.closest?.('a[href]')?.href;
  if (/^https?:/.test(href ?? '')) return { url: href };
  const mouse = e.button === 2;
  const c = mouse ? document.caretPositionFromPoint?.(e.clientX, e.clientY) : null;
  if (/^(TEXTAREA|INPUT)$/.test(el.tagName)) {
    const pos = c?.offsetNode === el ? c.offset : el.selectionStart;
    return pos === null || pos === undefined ? null : linkAt(el.value, pos);
  }
  // Older WebKit only knows the other function.
  const r = mouse && !c ? document.caretRangeFromPoint?.(e.clientX, e.clientY) : null;
  const [node, offset] = c ? [c.offsetNode, c.offset] : r ? [r.startContainer, r.startOffset] : [];
  const block = el.closest?.('td, p, li, dd, blockquote, pre');
  if (node?.nodeType === 3 && block?.contains(node)) {
    const before = document.createRange();
    before.setStart(block, 0);
    before.setEnd(node, offset);
    const l = linkAt(block.textContent, before.toString().length);
    if (l) return l;
  }
  const page = el.closest?.('[data-page]');
  return page ? { title: page.dataset.page, wiki: page.dataset.wiki } : null;
}
