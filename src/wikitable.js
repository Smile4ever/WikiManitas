// Reads a table in wikitext, changes it and writes it back. Every piece keeps its own source, so what did not change stays
// the same to the letter. What is not certain is refused. The rules are those of doTableStuff in MediaWiki's parser.
// No Svelte here, so that node can test it.
//
// A table: { open, caption, rows: [{ sep, cells }], close }. `sep` is everything from the end of the row before to the first cell.
// A cell: { mark, nl, attrs, lead, text, head, touched }. `mark` ends with | or ! on a new line (nl), or else with || or !!.
import { LINK, TEMPLATE, UNCLOSED, mask } from './mask.js';

const BLANK = /^[ \t\n\u0002]*$/;
const START = /^[ \t\u0002]*(?::+[ \t\u0002]*)?\{\u0002*\|/;
const END = /^[ \t\u0002]*\|\u0002*\}/;
const trimEnd = (s) => s.replace(/[ \t\n]+$/, '');
const trim = (s) => trimEnd(s).replace(/^[ \t\n]+/, '');
/** The lines of a masked text: [from, line]. */
function* lines(masked, from = 0) {
  for (let i = from; i <= masked.length;) {
    const e = masked.indexOf('\n', i),
      end = e < 0 ? masked.length : e;
    yield [i, masked.slice(i, end)];
    i = end + 1;
  }
}

/** The part before the first | of a cell, with that sign. In front of a link it is not a sign of the table. */
function attributes(masked) {
  const line = masked.split('\n', 1)[0],
    i = line.indexOf('|');
  return i < 0 || line.slice(0, i).includes(LINK) || /\[\[|-\{/.test(line.slice(0, i)) ? 0 : i + 1;
}
function content(src, masked, from, until) {
  const a = attributes(masked.slice(from, until)),
    rest = src.slice(from + a, until),
    text = trim(rest);
  return { attrs: src.slice(from, from + a), lead: text ? /^[ \t\n]*/.exec(rest)[0] : '', text };
}

/** Reads one table, from {| up to and including |}. Gives { table } or { error }: 'nested', 'template' or 'broken'. */
export function parse(src) {
  const { masked, ranges } = mask(src);
  /**
   * Where each part of the table begins. `extra`: a template on a line of its own follows this cell.
   * @type {{ kind: string, start: number, after: number, nl?: boolean, head?: boolean, extra?: boolean }[]}
   */
  const marks = [];
  // On a template page, what is in these is not always there.
  if (/<\/?(?:noinclude|includeonly|onlyinclude)\b/i.test(masked)) return { error: 'template' };
  let ended = false,
    loose = false;
  for (const [at, line] of lines(masked)) {
    if (!at) {
      if (!/^\{\u0002*\|/.test(line)) return { error: 'broken' };
      marks.push({ kind: 'open', start: 0, after: line.length });
      continue;
    }
    const first = /^[ \t\u0002]*/.exec(line)[0].length,
      start = at - 1,
      now = line.slice(first);
    if (START.test(line)) return { error: 'nested' };
    if (now[0] === TEMPLATE) {
      if (/^\{\{\s*(?:[!()+-]{1,2}|=)\s*\}\}/.test(src.slice(at + first))) return { error: 'template' };
      const last = marks.at(-1);
      if (last.kind !== 'cell') return { error: 'template' };
      loose = true;
      last.extra ||= !BLANK.test(masked.slice(last.after, at));
    }
    if (ranges.some((r) => r.link && r.from < at && r.until > at) && /[|!]/.test(src[at + first]))
      return { error: 'broken' };
    if (END.test(line)) {
      const after = at + END.exec(line)[0].length;
      if (after !== src.length) return { error: 'broken' };
      marks.push({ kind: 'end', start, after });
      ended = true;
      break;
    }
    if (/^\|\u0002*-/.test(now)) {
      marks.push({ kind: 'row', start, after: at + line.length });
      continue;
    }
    if (/^\|\u0002*\+/.test(now)) {
      if (line.includes('||')) return { error: 'broken' };
      marks.push({ kind: 'caption', start, after: at + first + /^\|\u0002*\+/.exec(now)[0].length });
      continue;
    }
    if (now[0] !== '|' && now[0] !== '!') continue;
    const head = now[0] === '!';
    marks.push({ kind: 'cell', start, after: at + first + 1, nl: true, head });
    const cells = head ? line.slice(0, first + 1) + line.slice(first + 1).replaceAll('!!', '||') : line;
    for (let i = cells.indexOf('||', first + 1); i >= 0; i = cells.indexOf('||', i + 2))
      marks.push({ kind: 'cell', start: at + i, after: at + i + 2, nl: false, head });
  }
  if (!ended) return { error: loose ? 'template' : 'broken' };
  // {{!}}{{!}} makes two cells, and the wiki also cuts a link with || in two.
  for (const [i, r] of ranges.entries()) {
    const s = src.slice(r.from, r.until),
      next = ranges[i + 1];
    if (
      r.link
        ? s.replace(/\{\{[^]*?\}\}/g, '').includes('||')
        : /^\{\{\s*!!\s*\}\}$/.test(s) ||
          (/^\{\{\s*!\s*\}\}$/.test(s) &&
            next?.from === r.until &&
            /^\{\{\s*!\s*\}\}$/.test(src.slice(next.from, next.until)))
    )
      return { error: r.link ? 'broken' : 'template' };
  }
  return build(src, masked, marks);
}
function build(src, masked, marks) {
  const table = { open: '', caption: null, rows: [], close: '' };
  /** @type {{ sep: string, cells: any[], extra?: boolean } | null} */
  let row = null;
  let pending = null,
    from = 0;
  for (const [n, m] of marks.entries()) {
    const until = marks[n + 1]?.start ?? src.length;
    if (m.kind === 'end') {
      table.close = (pending ?? '') + src.slice(from, m.after);
      break;
    }
    if (m.kind === 'open' || m.kind === 'row') {
      // Text that is in no cell ends up above the table on the wiki.
      if (!BLANK.test(masked.slice(m.after, until)))
        return { error: masked.slice(m.after, until).includes(TEMPLATE) ? 'template' : 'broken' };
      if (m.kind === 'open') table.open = src.slice(0, until);
      else {
        pending = (pending ?? '') + src.slice(from, until);
        row = null;
      }
      from = until;
      continue;
    }
    const c = { mark: src.slice(from, m.after), ...content(src, masked, m.after, until) };
    from = m.after + c.attrs.length + c.lead.length + c.text.length;
    if (m.kind === 'caption') {
      if (table.caption || table.rows.length || pending !== null) return { error: 'broken' };
      table.caption = c;
      continue;
    }
    // Such a template often gives the cell a width of its own.
    if (/^\{\{[^]*?\b(?:col|row)span\s*=/i.test(c.text) && masked.slice(from - c.text.length)[0] === TEMPLATE) {
      const inner = masked.slice(from - c.text.length, from).match(/^\u0003+/)[0].length;
      if (/\b(?:col|row)span\s*=/i.test(c.text.slice(0, inner))) return { error: 'template' };
    }
    if (!row) {
      row = { sep: pending ?? '', cells: [] };
      pending = null;
      table.rows.push(row);
    }
    row.cells.push({ ...c, nl: m.nl, head: m.head });
    if (m.extra) row.extra = true;
  }
  if (!table.rows.length) return { error: 'broken' };
  // A template on a line of its own can stand for the other cells of this row.
  const { width, at } = layout(table);
  if (table.rows.some((r, i) => r.extra && at[i].length < width)) return { error: 'template' };
  for (const r of table.rows) delete r.extra;
  return { table };
}

/** The table around the cursor: { from, until, table }, { error }, or null if there is none. */
export function tableAt(text, cursor) {
  const { masked, ranges } = mask(text),
    open = [],
    found = [];
  const around = ranges.find((r) => !r.link && r.from < cursor && cursor < r.until);
  if (around && /^[ \t:]*(?:\{\||\{\{\(!\}\}|\{\{\{!\}\})/m.test(text.slice(around.from, cursor)))
    return { error: 'template' };
  for (const [at, line] of lines(masked)) {
    if (START.test(line)) open.push([at, at + line.indexOf('{')]);
    else if (open.length && END.test(line)) {
      const [start, from] = open.pop();
      found.push({ start, from, until: at + END.exec(line)[0].length });
    }
  }
  const mine = found.filter((t) => t.start <= cursor && cursor <= t.until).sort((a, b) => b.from - a.from)[0];
  if (mine) return { ...mine, ...parse(text.slice(mine.from, mine.until)) };
  // Without an end the table goes on; do not take the rest of the page for it.
  const lost = open.findLast(([start, from]) => {
    const e = masked.slice(from).search(/\n=+[^\n]+=+[ \t\u0002]*(?=\n|$)/);
    return start <= cursor && (e < 0 || cursor <= from + e);
  });
  return lost ? parse(text.slice(lost[1])) : null;
}
/** Where a new table can go: after the line of the cursor, and after the template or link that it is in. */
export function placeFor(text, cursor) {
  const { masked } = mask(text, false),
    e = masked.indexOf('\n', cursor);
  return e < 0 ? text.length : e;
}
/** The text of a new table, on lines of its own. */
export function onOwnLine(text, at, table) {
  const line = text.slice(text.lastIndexOf('\n', at - 1) + 1, at);
  return (line.trim() ? '\n' : '') + table + (at < text.length && text[at] !== '\n' ? '\n' : '');
}

const SPAN = {
  colspan: /(^|[\s"'])colspan\s*=\s*(["']?)\s*(\d+)\s*\2/i,
  rowspan: /(^|[\s"'])rowspan\s*=\s*(["']?)\s*(\d+)\s*\2/i,
};
const spanOf = (c, name) => {
  const m = SPAN[name].exec(c.attrs);
  return m ? Math.min(Number(m[3]), 1000) : 1;
};
function spanned(c, name, n) {
  const attrs = c.attrs.replace(SPAN[name], (s, before, _, old) =>
    n === 1 ? (before.trim() ? before : '') : s.replace(new RegExp(`${old}(?=\\D*$)`), n),
  );
  return { ...c, attrs: /^[ \t]*\|$/.test(attrs) ? '' : attrs };
}
/** Which cell is where. `at[row][column]` is { r, i, c, cs, rs }: the row and number of the cell, its column and its size. */
export function layout(t) {
  const at = t.rows.map(() => []);
  t.rows.forEach((row, r) => {
    let c = 0;
    row.cells.forEach((cell, i) => {
      while (at[r][c]) c++;
      const cs = Math.max(1, spanOf(cell, 'colspan')),
        rows = spanOf(cell, 'rowspan');
      const p = { r, i, c, cs, rs: Math.min(rows || Infinity, t.rows.length - r) };
      for (let y = r; y < r + p.rs; y++) for (let x = c; x < c + cs; x++) at[y][x] ??= p;
      c += cs;
    });
  });
  return { at, width: Math.max(1, ...at.map((x) => x.length)) };
}

/** A character that would be markup of the table gets its code. Only for text that you changed. */
function safe(c, head) {
  // With the spaces in front, because what comes after a line break has other rules.
  const { masked } = mask(c.lead + c.text),
    n = c.lead.length;
  return c.text.replace(/\||!/g, (s, i) => {
    if (masked[n + i] !== s) return s;
    const before = masked.slice(0, n + i),
      first = !before.includes('\n'),
      next = masked[n + i + 1];
    const sign = !first
      ? /\n[ \t\u0002]*$/.test(before)
      : s === '!'
        ? head && next === '!'
        : !c.attrs || next === '|' || before.endsWith('|');
    return sign ? (s === '!' ? '&#33;' : '&#124;') : s;
  });
}
function rowText(row, n) {
  let line = null,
    before = '',
    ending = '';
  return (
    (n && !row.sep ? '\n|-' : row.sep) +
    row.cells
      .map((c, i) => {
        const sign = c.head ? '!' : '|',
          nl = !i || c.nl || c.head !== line || before.includes('\n');
        let mark = c.mark;
        if (nl) {
          mark = c.nl ? mark.slice(0, -1) + sign : `\n${sign}`;
          line = c.head;
        } else if (!line) mark = mark.replace(/!!$/, '||');
        // Three signs in a row would be cut in another place.
        if (!nl && /[|!]/.test(mark[0]) && (ending === '|' || ending === mark[0])) mark = ` ${mark}`;
        const text = c.touched ? safe(c, line) : c.text;
        // |- |+ and |} mean something else.
        const gap = nl && !c.head && !c.attrs && !c.lead && /^[-+}]/.test(text) ? ' ' : '';
        before = mask(c.lead + c.text).masked;
        ending = (c.attrs + c.lead + text).at(-1);
        return mark + c.attrs + c.lead + gap + text;
      })
      .join('')
  );
}
const captionText = (c) => (c ? c.mark + c.attrs + c.lead + (c.touched ? safe(c, false) : c.text) : '');
export const write = (t) => t.open + captionText(t.caption) + t.rows.map(rowText).join('') + t.close;

/** Brackets or a tag without an end would take the cells after it along. */
const unfinished = (text) => {
  const { masked } = mask(text);
  return /\{\{|\}\}|\[\[/.test(masked) || UNCLOSED.test(masked) || /<!--(?![^]*-->)/.test(text);
};
/** The text of the table, after reading it again to be certain: { text }, or { wrong } with the row and number of the cell, 'caption' or 'table'. */
export function finished(t) {
  if (t.caption?.touched && unfinished(t.caption.text)) return { wrong: 'caption' };
  for (const [r, row] of t.rows.entries())
    for (const [i, c] of row.cells.entries()) if (c.touched && unfinished(c.text)) return { wrong: [r, i] };
  const text = write(t),
    { table } = parse(text);
  const same = (a, b, line) =>
    !!a === !!b && (!a || (a.touched ? safe(a, line) : a.text) === b.text) && a?.attrs.trim() === b?.attrs.trim();
  if (!table) return { wrong: 'table' };
  if (!same(t.caption, table.caption, false)) return { wrong: 'caption' };
  for (const [r, row] of t.rows.entries()) {
    const now = table.rows[r]?.cells ?? [];
    for (const [i, c] of row.cells.entries())
      if (!now[i] || now[i].head !== c.head || !same(c, now[i], c.head)) return { wrong: [r, i] };
    if (now.length !== row.cells.length) return { wrong: [r, row.cells.length - 1] };
  }
  return table.rows.length === t.rows.length ? { text } : { wrong: 'table' };
}

// The changes. Each gives a new table, or null if merged cells are in the way.
const withRow = (t, r, cells) => ({ ...t, rows: t.rows.map((x, n) => (n === r ? { ...x, cells } : x)) });
const withCell = (t, r, i, change) =>
  withRow(
    t,
    r,
    t.rows[r].cells.map((c, n) => (n === i ? change(c) : c)),
  );
const EMPTY = { attrs: '', lead: ' ', text: '', touched: true };
const payload = ({ attrs, lead, text, head, touched }) => ({ attrs, lead, text, head, touched });
const zip = (slots, cells) => cells.map((c, i) => ({ ...payload(c), mark: slots[i].mark, nl: slots[i].nl }));
/** How cells after the first are written here: on the same line or on their own. */
function manner(t, row) {
  const c = [row, ...t.rows].flatMap((x) => x?.cells.slice(1, 2) ?? [])[0];
  if (!c) return { mark: ' ||', nl: false };
  return c.nl ? { mark: '\n|', nl: true } : { mark: /[ \t]*(?:\|\||!!)$/.exec(c.mark)[0], nl: false };
}
/** The cells move up, but the way the row is written stays. */
function put(t, row, i, cell) {
  const slots = [...row.cells],
    cells = [...row.cells];
  cells.splice(i, 0, { ...EMPTY, head: row.cells.length > 0 && row.cells.every((c) => c.head), ...cell });
  if (!slots.length) return zip([{ mark: '\n|', nl: true }], cells);
  slots.splice(Math.max(1, i), 0, manner(t, row));
  return zip(slots, cells);
}
function take(row, i) {
  const slots = [...row.cells],
    cells = row.cells.filter((_, n) => n !== i);
  // A comment in front of the next cell stays.
  slots.splice(i || (/<!--/.test(slots[1]?.mark) && slots[1].nl ? 0 : 1), 1);
  return zip(slots, cells);
}
const own = (at, r) => [...new Set(at[r])].filter((p) => p?.r === r);

export function setText(t, r, i, text) {
  const now = trim(text.replace(/\r\n?/g, '\n'));
  return withCell(t, r, i, (c) => {
    if (c.text === now) return c;
    // A list only works at the beginning of a line.
    const list = /^[*#:;][^\n]*\n[*#:;]/.test(now);
    return {
      ...c,
      text: now,
      touched: true,
      lead: list ? (c.lead.includes('\n') ? c.lead : '\n') : c.text ? c.lead : ' ',
    };
  });
}
export const setHead = (t, spots, head) =>
  spots.reduce((x, [r, i]) => withCell(x, r, i, (c) => (c.head === head ? c : { ...c, head, touched: true })), t);
/** The cells that begin in a row, or in a column. */
export const inRow = (t, r) => t.rows[r].cells.map((_, i) => [r, i]);
export const inColumn = (t, c) => {
  const { at } = layout(t);
  return t.rows.flatMap((_, r) =>
    own(at, r)
      .filter((p) => p.c === c)
      .map((p) => [r, p.i]),
  );
};

export function setCaption(t, text) {
  const now = trim(text.replace(/\r\n?|\n/g, ' ')),
    c = t.caption;
  if ((c?.text ?? '') === now) return t;
  if (!now && !c.attrs) return { ...t, caption: null };
  return { ...t, caption: { mark: '\n|+', attrs: '', ...c, lead: c?.text ? c.lead : ' ', text: now, touched: true } };
}
const CLASS = /(^|[\s"'|])class\s*=\s*(?:"([^"\n]*)"|'([^'\n]*)'|([^\s"'|]+))/i;
const SORTABLE = /(^|[\s"'])sortable(?=$|[\s"'])/i;
/** The class attribute of the table: where its value begins, and the value. */
function classOf(t) {
  const m = CLASS.exec(mask(t.open).masked.split('\n', 1)[0]),
    value = m && (m[2] ?? m[3] ?? m[4]);
  if (!m) return null;
  const from = m.index + m[0].length - value.length - (m[4] === undefined ? 1 : 0);
  return { from, until: from + value.length, value: t.open.slice(from, from + value.length), bare: m[4] !== undefined };
}
export const sortable = (t) => SORTABLE.test(classOf(t)?.value ?? '');
export function setSortable(t, on) {
  if (sortable(t) === on) return t;
  const c = classOf(t),
    put = (from, until, s) => ({ ...t, open: t.open.slice(0, from) + s + t.open.slice(until) });
  if (!c) {
    const end = trimEnd(t.open.split('\n', 1)[0]).length;
    return put(end, end, ' class="sortable"');
  }
  const value = on
    ? `${c.value}${c.value ? ' ' : ''}sortable`
    : c.value.replace(/(^|\s+)sortable(?=$|\s)/i, '').trimStart();
  return put(c.from, c.until, c.bare ? `"${value}"` : value);
}

export function addRow(t, n) {
  const { at, width } = layout(t),
    wider = new Set(),
    cells = [];
  for (let c = 0; c < width; c++) {
    const p = at[n - 1]?.[c];
    if (p && p === at[n]?.[c]) wider.add(p);
    else cells.push({ ...EMPTY, head: false });
  }
  if (!cells.length) return null;
  let out = t;
  for (const p of wider)
    out = withCell(out, p.r, p.i, (c) => {
      const s = spanOf(c, 'rowspan');
      return s ? spanned(c, 'rowspan', s + 1) : c;
    });
  const slots = cells.map((_, i) => (i ? manner(t, t.rows[n - 1] ?? t.rows[n]) : { mark: '\n|', nl: true }));
  const rows = [...out.rows];
  rows.splice(n, 0, { sep: !n && !rows[0].sep ? '' : '\n|-', cells: zip(slots, cells) });
  return { ...out, rows };
}
export function dropRow(t, r) {
  if (t.rows.length < 2) return null;
  const { at } = layout(t);
  let out = t,
    n = 0;
  for (const p of new Set(at[r])) {
    if (!p || (p.r === r && p.rs < 2)) continue;
    const c = t.rows[p.r].cells[p.i],
      s = spanOf(c, 'rowspan'),
      less = s > 1 ? spanned(c, 'rowspan', s - 1) : c;
    if (p.r < r) out = withCell(out, p.r, p.i, () => less);
    // The cell goes on in the next row.
    else {
      const i = own(at, r + 1).filter((q) => q.c < p.c).length + n++;
      out = withRow(out, r + 1, put(out, out.rows[r + 1], i, payload(less)));
    }
  }
  return { ...out, rows: out.rows.filter((_, n) => n !== r) };
}
export function moveRow(t, r, step) {
  const a = Math.min(r, r + step),
    b = a + 1;
  if (a < 0 || b >= t.rows.length) return null;
  const { at, width } = layout(t),
    tall = (p) => p && spanOf(t.rows[p.r].cells[p.i], 'rowspan') !== 1;
  for (let c = 0; c < width; c++) {
    const [p, q] = [at[a][c], at[b][c]];
    if (p && p === q ? p.r === a : tall(p) || tall(q)) return null;
  }
  const rows = [...t.rows],
    first = rows[a].sep;
  [rows[a], rows[b]] = [rows[b], first ? rows[a] : { ...rows[a], sep: '\n|-' }];
  return { ...t, rows };
}
export function addColumn(t, n) {
  const { at } = layout(t),
    wider = new Set();
  let out = t;
  t.rows.forEach((row, r) => {
    const p = at[r][n - 1];
    if (p && p === at[r][n]) wider.add(p);
    else if (n <= at[r].length) out = withRow(out, r, put(t, row, own(at, r).filter((q) => q.c < n).length, {}));
  });
  for (const p of wider) out = withCell(out, p.r, p.i, (c) => spanned(c, 'colspan', p.cs + 1));
  return out;
}
export function dropColumn(t, n) {
  const { at, width } = layout(t);
  if (width < 2) return null;
  let out = t;
  for (const p of [...new Set(at.map((x) => x[n]).filter(Boolean))]) {
    if (p.cs > 1) out = withCell(out, p.r, p.i, (c) => spanned(c, 'colspan', p.cs - 1));
    else out = withRow(out, p.r, take(out.rows[p.r], p.i));
  }
  // The wiki leaves out a row without cells.
  for (let r = out.rows.length - 1; r >= 0; r--)
    if (!out.rows[r].cells.length) {
      out = dropRow(out, r);
      if (!out) return null;
    }
  return out;
}
export function moveColumn(t, n, step) {
  const a = Math.min(n, n + step),
    b = a + 1,
    { at, width } = layout(t);
  if (a < 0 || b >= width) return null;
  if (at.some((x) => x[a] !== x[b] && (x[a]?.cs > 1 || x[b]?.cs > 1))) return null;
  let out = t;
  t.rows.forEach((row, r) => {
    const [p, q] = [at[r][a], at[r][b]];
    if (p === q || p?.r !== r) return;
    if (!q) out = withRow(out, r, put(t, row, p.i, { head: row.cells[p.i].head }));
    else if (q.r === r) {
      const cells = [...row.cells];
      [cells[p.i], cells[q.i]] = [cells[q.i], cells[p.i]];
      out = withRow(out, r, zip(row.cells, cells));
    }
  });
  return out;
}
/** A row that stops too early gets empty cells, up to and including this column. */
export function fillRow(t, r, c) {
  let out = t;
  while (!layout(out).at[r][c]) out = withRow(out, r, put(out, out.rows[r], out.rows[r].cells.length, {}));
  return out;
}

const plain = (s) => trim(s).replace(/[ \t]*\n[ \t]*/g, '<br>');
/** Puts the values in the table, from this cell to the right and down; the table grows if needed. */
export function paste(t, r, c, values) {
  const wide = Math.max(...values.map((x) => x.length));
  let out = t;
  while (out.rows.length < r + values.length) out = addRow(out, out.rows.length);
  for (let n = layout(out).width; n < c + wide; n++) out = addColumn(out, n);
  let { at } = layout(out);
  for (const [y, row] of values.entries()) {
    for (const x of row.keys())
      if (!at[r + y][c + x]) {
        out = fillRow(out, r + y, c + x);
        ({ at } = layout(out));
      }
    for (const [x, value] of row.entries()) {
      const p = at[r + y][c + x];
      if (p.r !== r + y || p.c !== c + x || p.cs > 1 || p.rs > 1) return null;
      out = setText(out, p.r, p.i, plain(value));
    }
  }
  return out;
}
/** Cells from a spreadsheet: tabs between them, quotes around one with a line break. */
export function cellsIn(text) {
  const rows = [[]],
    s = text.replace(/\r\n?/g, '\n').replace(/\n$/, '');
  for (let i = 0; ;) {
    const q = s[i] === '"' ? /^"((?:[^"]|"")*)"(?=[\t\n]|$)/.exec(s.slice(i)) : null;
    const end = q ? i + q[0].length : i + /^[^\t\n]*/.exec(s.slice(i))[0].length;
    rows.at(-1).push(q ? q[1].replaceAll('""', '"') : s.slice(i, end));
    if (end >= s.length) return rows;
    if (s[end] === '\n') rows.push([]);
    i = end + 1;
  }
}
/** A new table; the first row has the headers. */
export function newTable(values) {
  const width = Math.max(...values.map((x) => x.length));
  return {
    open: '{| class="wikitable"',
    caption: null,
    close: '\n|}',
    rows: values.map((row, r) => ({
      sep: '\n|-',
      cells: Array.from({ length: width }, (_, i) => ({
        ...EMPTY,
        text: plain(row[i] ?? ''),
        head: !r,
        mark: i ? (r ? ' ||' : ' !!') : r ? '\n|' : '\n!',
        nl: !i,
      })),
    })),
  };
}
export const blankTable = (rows = 3, columns = 3) =>
  newTable(Array.from({ length: rows }, () => Array(columns).fill('')));
export const isBlank = (t) => !t.caption && t.rows.every((r) => r.cells.every((c) => !c.text));
