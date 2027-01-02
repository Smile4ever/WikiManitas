// Colours for wikitext. Only an aid for the eye: whatever is not recognised stays plain text.
const TOKEN = new RegExp(
  [
    /(?<c><!--[^]*?(?:-->|$)|<nowiki>[^]*?(?:<\/nowiki>|$))/,
    /(?<open><ref\b(?:"[^"\n]*"|[^<>"\n])*(?<!\/)>)/,
    /(?<shut><\/ref\s*>)/,
    /(?<g><\/?[a-z][a-z0-9]*\b(?:"[^"\n]*"|[^<>"\n])*>)/,
    /(?<h>^=+[^\n]*=+[ \t]*$)/,
    /(?<t>\{\{\{?[^|{}[\]<>\n]*)/,
    /(?<e>\}\}\}?)/,
    /(?<l>\[\[[^|[\]\n]*|\]\])/,
    /(?<x>https?:\/\/[^\s\]|<>{}]+)/,
    /(?<p>\|[^|=[\]{}<>\n]*=)/,
    /(?<b>'{2,})/,
  ]
    .map((r) => r.source)
    .join('|'),
  'gim',
);
const safe = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');

/** HTML per line. Each line keeps exactly the same characters, so that it lies under the text field. */
export function highlight(text) {
  const lines = [''];
  // Within a footnote everything is dimmed; parameter names only exist within a template.
  let [deep, note, last] = [0, false, 0];
  const put = (s, kind) => {
    if (!s) return;
    s.split('\n').forEach((piece, i) => {
      if (i) lines.push('');
      if (piece) lines[lines.length - 1] += kind ? `<i class="${kind}">${safe(piece)}</i>` : safe(piece);
    });
  };
  for (const m of text.matchAll(TOKEN)) {
    const kind = Object.keys(m.groups).find((k) => m.groups[k] !== undefined);
    put(text.slice(last, m.index), note ? 'r' : '');
    last = m.index + m[0].length;
    if (kind === 'open') note = true;
    if (kind === 't') deep++;
    if (kind === 'e') deep = Math.max(0, deep - 1);
    put(
      m[0],
      kind === 'open' || kind === 'shut'
        ? 'g'
        : kind === 'e'
          ? 't'
          : kind === 'p' && !deep
            ? ''
            : note && kind !== 'c'
              ? 'r'
              : kind,
    );
    if (kind === 'shut') note = false;
  }
  put(text.slice(last), note ? 'r' : '');
  return lines;
}

/** Puts the lines in the element. What stayed the same is left alone, so that typing in a long text stays fast. */
export function fillLines(box, before, after) {
  let [a, z] = [0, 0];
  const most = Math.min(before.length, after.length);
  while (a < most && before[a] === after[a]) a++;
  while (z < most - a && before[before.length - 1 - z] === after[after.length - 1 - z]) z++;
  for (let i = before.length - z - 1; i >= a; i--) box.children[i].remove();
  const place = box.children[a] ?? null;
  const fresh = document.createElement('template');
  fresh.innerHTML = after
    .slice(a, after.length - z)
    .map((l) => `<div>${l}</div>`)
    .join('');
  box.insertBefore(fresh.content, place);
}

/** Ranges in the element for places in the text; `spots` is sorted: [[from, long], ...]. */
export function ranges(box, text, spots) {
  const out = [];
  let [row, start, k] = [0, 0, 0];
  const rows = text.split('\n');
  /** @type {(at: number) => [Node, number]} */
  const point = (at) => {
    while (row < rows.length - 1 && at > start + rows[row].length) {
      start += rows[row].length + 1;
      row++;
    }
    let [left, node] = [at - start, box.children[row]];
    const walk = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
    const next = () => /** @type {Text | null} */ (walk.nextNode());
    for (let n = next(); n; n = next()) {
      if (left <= n.length) return [n, left];
      left -= n.length;
    }
    return [node, 0];
  };
  for (; k < spots.length; k++) {
    const r = document.createRange();
    r.setStart(...point(spots[k][0]));
    const [r0, s0] = [row, start];
    r.setEnd(...point(spots[k][0] + spots[k][1]));
    // The next one can begin before the end of this one.
    [row, start] = [r0, s0];
    out.push(r);
  }
  return out;
}
