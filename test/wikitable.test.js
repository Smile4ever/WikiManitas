// node --test test/wikitable.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import * as T from '../src/wikitable.js';

const TABLES = {
  'one cell per line': `{| class="wikitable"
|-
! Country
! Production (t)
|-
| [[Brazil]]
| 3,000,000
|-
| [[Vietnam|Viet Nam]]
| align="right" | 1,650,000
|}`,
  'cells on one line, without spaces': `{|class=wikitable
!Year!!Title||Role
|-
|1994||''[[Friends]]''||{{n/a|no | role}}
|-
|2001||[[File:Cup.jpg|thumb|100px|A [[cup]]|alt=x]]||<ref name="a">{{cite web|url=https://example.org/?a=1||b}}</ref>
|}`,
  'attributes, merged cells, comments and blank lines': `{| class="wikitable sortable" style="width:80%" border=1
<!-- made by hand -->
|+ style="text-align:left" | Roasts <!-- a | b -->
of the world

|- style="background:#eee"
! scope="col" rowspan="2" | Name
! colspan=2 | Roast

|-
! Light !! data-sort-type="number" | Dark
|-
<!-- the first one -->
| Cinnamon   || style='color:red' | yes
* a list
* in a cell   
|  no

|- 
|-
| colspan="3" style="text-align:center" | ''none'' <nowiki>|| x</nowiki>
  |}`,
  'templates around the edges': `{| {{table style|a=1}}
|- {{row style}}
| {{yes}} || {{!}} || -5
|-
|{{Flag|BE}}<br />Ghent
{{small|new line}}
|
{{infobox
| a = b
| c = d
}}
|+5
|-5
||
|}`.replace('|+5\n|-5\n||\n', '| +5\n'),
  'no row sign, mixed lines': `{|\t
| a || b ||
! c || d !! e
| |f|| g | h | i
|----- style="x"
|
|   
| ||
|}`,
  'mathematics, galleries and wide characters': `{| class="wikitable"
|+Tableau 🍵
! <math>a || b</math> !! 名前
|-
| <gallery>
A.jpg|b
|-
</gallery> || <!-- x
| y -->茶 wow!! || [https://example.org a]
|}`,
};
const read = (s) => { const { table, error } = T.parse(s); assert.ok(table, `${error}: ${s}`); return table; };
/** What a reader sees: per row the texts of the cells, with a ! for a header. */
const seen = (t) => t.rows.map((r) => r.cells.map((c) => (c.head ? '!' : '') + c.text));
const done = (t) => { const r = T.finished(t); assert.ok(r.text !== undefined, JSON.stringify(r.wrong) + T.write(t)); return r.text; };

test('a table that did not change is the same to the letter', () => {
  for (const [name, s] of Object.entries(TABLES)) {
    assert.equal(T.write(read(s)), s, name);
    assert.equal(done(read(s)), s, name);
  }
});
test('the cells are those of the wiki', () => {
  assert.deepEqual(seen(read(TABLES['cells on one line, without spaces'])), [
    ['!Year', '!Title', '!Role'], ['1994', "''[[Friends]]''", '{{n/a|no | role}}'],
    ['2001', '[[File:Cup.jpg|thumb|100px|A [[cup]]|alt=x]]', '<ref name="a">{{cite web|url=https://example.org/?a=1||b}}</ref>'],
  ]);
  const t = read(TABLES['attributes, merged cells, comments and blank lines']);
  assert.equal(t.caption.text, 'Roasts <!-- a | b -->\nof the world');
  assert.deepEqual(seen(t), [['!Name', '!Roast'], ['!Light', '!Dark'], ['Cinnamon', 'yes\n* a list\n* in a cell', 'no'], ["''none'' <nowiki>|| x</nowiki>"]]);
  assert.deepEqual(T.layout(t).at.map((r) => r.map((p) => [p.r, p.i])), [[[0, 0], [0, 1], [0, 1]], [[0, 0], [1, 0], [1, 1]], [[2, 0], [2, 1], [2, 2]], [[3, 0], [3, 0], [3, 0]]]);
  assert.deepEqual(seen(read(TABLES['no row sign, mixed lines'])), [['a', 'b', '', '!c', '!d', '!e', 'f', 'g | h | i'.slice(4)], ['', '', '', '']]);
});
test('a change touches only that cell', () => {
  for (const s of Object.values(TABLES)) {
    const t = read(s), r = t.rows.length - 1, i = t.rows[r].cells.length - 1, c = t.rows[r].cells[i];
    const out = done(T.setText(t, r, i, 'Coffee'));
    const before = T.write({ ...t, close: '', rows: t.rows.map((x, n) => (n === r ? { ...x, cells: x.cells.slice(0, i) } : x)) });
    assert.ok(out.startsWith(before + c.mark + c.attrs), out);
    assert.ok(out.endsWith(t.close));
    // And back again.
    assert.equal(done(T.setText(T.setText(t, 0, 0, 'x'), 0, 0, t.rows[0].cells[0].text)), s);
  }
});
test('signs of a table in what you type are no signs of a table', () => {
  const t = read(TABLES['one cell per line']);
  for (const x of ['a|b', 'a||b', '-5', '+5', '}', '|x', 'a\n|-\nb', 'a\n! b', 'a !! b', '{| x\n|}', '!x', 'a\n|}', '|', '||||', 'a | b [[c|d]] {{e|f}}', '\n a \n']) {
    for (const [r, i] of [[0, 0], [1, 0], [2, 1]]) {
      const out = done(T.setText(t, r, i, x)), now = read(out);
      assert.deepEqual(now.rows.map((y) => y.cells.length), [2, 2, 2], out);
      assert.equal(now.rows[r].cells[i].text.replaceAll('&#124;', '|').replaceAll('&#33;', '!'), x.trim());
    }
  }
  assert.match(done(T.setText(t, 2, 1, 'a | b')), /align="right" \| a \| b\n/);
  assert.match(done(T.setText(t, 1, 1, '* a\n* b')), /\|\n\* a\n\* b\n/);
  assert.match(done(T.setText(read('{|\n|a\n|b\n|}'), 0, 0, '-5')), /\|-5|\| -5/);
});
test('a cell that is not finished is refused', () => {
  const t = read(TABLES['one cell per line']);
  for (const x of ['{{a', '[[a', '<!-- a', '<ref>a', '<nowiki>', 'a}}']) assert.deepEqual(T.finished(T.setText(t, 1, 1, x)), { wrong: [1, 1] }, x);
  assert.deepEqual(T.finished(T.setCaption(t, '{{a')), { wrong: 'caption' });
});
test('rows', () => {
  const s = '{|\n| a || b\n|- class="x"\n| c\n| d\n|}', t = read(s);
  assert.equal(done(T.addRow(t, 0)), '{|\n|  || \n|-\n| a || b\n|- class="x"\n| c\n| d\n|}');
  assert.equal(done(T.addRow(t, 2)), '{|\n| a || b\n|- class="x"\n| c\n| d\n|-\n| \n| \n|}');
  assert.equal(done(T.moveRow(t, 0, 1)), '{|\n|- class="x"\n| c\n| d\n|-\n| a || b\n|}');
  assert.equal(done(T.dropRow(t, 0)), '{|\n|- class="x"\n| c\n| d\n|}');
  assert.equal(T.moveRow(t, 1, 1), null);
  assert.equal(T.dropRow(T.dropRow(t, 0), 0), null);
});
test('columns keep the way the row is written', () => {
  const s = '{|\n! a !! b !! c\n|-\n| 1 || style="x" | 2 || 3\n|-\n| 4\n| 5\n| 6\n|}', t = read(s);
  assert.equal(done(T.moveColumn(t, 0, 1)), '{|\n! b !! a !! c\n|-\n| style="x" | 2 || 1 || 3\n|-\n| 5\n| 4\n| 6\n|}');
  assert.equal(done(T.dropColumn(t, 0)), '{|\n! b !! c\n|-\n| style="x" | 2 || 3\n|-\n| 5\n| 6\n|}');
  assert.equal(done(T.addColumn(t, 3)), '{|\n! a !! b !! c !! \n|-\n| 1 || style="x" | 2 || 3 || \n|-\n| 4\n| 5\n| 6\n| \n|}');
  assert.deepEqual(seen(read(done(T.addColumn(t, 0)))), [['!', '!a', '!b', '!c'], ['', '1', '2', '3'], ['', '4', '5', '6']]);
});
test('headers', () => {
  const s = '{|\n| a || b || c\n|}', t = read(s);
  const one = T.setHead(t, [[0, 1]], true);
  assert.equal(done(one), '{|\n| a\n! b\n| c\n|}');
  assert.equal(done(T.setHead(one, [[0, 1]], false)), s);
  assert.equal(done(T.setHead(t, T.inRow(t, 0), true)), '{|\n! a || b || c\n|}');
  assert.equal(done(T.setHead(read('{|\n| wow!! || b\n|}'), [[0, 0]], true)), '{|\n! wow&#33;!\n| b\n|}');
});
test('merged cells', () => {
  const s = '{|\n| rowspan="2" | a || colspan="2" | b\n|-\n| c || d\n|-\n| e || f || g\n|}', t = read(s);
  const grid = (x) => { const u = read(done(x)), { at } = T.layout(u); return at.map((r) => r.map((p) => u.rows[p.r].cells[p.i].text || '.').join('')); };
  assert.deepEqual(grid(t), ['abb', 'acd', 'efg']);
  assert.deepEqual(grid(T.addRow(t, 1)), ['abb', 'a..', 'acd', 'efg']);
  assert.deepEqual(grid(T.addColumn(t, 2)), ['abbb', 'ac.d', 'ef.g']);
  assert.deepEqual(grid(T.addColumn(t, 1)), ['a.bb', 'a.cd', 'e.fg']);
  assert.deepEqual(grid(T.dropRow(t, 0)), ['acd', 'efg']);
  assert.deepEqual(grid(T.dropRow(t, 1)), ['abb', 'efg']);
  assert.deepEqual(grid(T.dropColumn(t, 0)), ['bb', 'cd', 'fg']);
  assert.deepEqual(grid(T.dropColumn(t, 2)), ['ab', 'ac', 'ef']);
  assert.equal(done(T.dropRow(t, 1)), '{|\n| a || colspan="2" | b\n|-\n| e || f || g\n|}');
  assert.equal(T.moveColumn(t, 0, 1), null);
  assert.deepEqual(grid(T.moveColumn(t, 1, 1)), ['abb', 'adc', 'egf'].map((x) => x));
  assert.equal(T.moveRow(t, 0, 1), null);
  assert.equal(T.moveRow(t, 1, 1), null);
});
test('caption and sorting', () => {
  const t = read(TABLES['one cell per line']);
  assert.match(done(T.setCaption(t, 'Coffee | tea')), /^\{\| class="wikitable"\n\|\+ Coffee &#124; tea\n\|-/);
  assert.equal(done(T.setCaption(T.setCaption(t, 'x'), '')), TABLES['one cell per line']);
  assert.match(done(T.setSortable(t, true)), /^\{\| class="wikitable sortable"\n/);
  assert.equal(done(T.setSortable(T.setSortable(t, true), false)), TABLES['one cell per line']);
  for (const [from, to] of [['{|', '{| class="sortable"'], ['{|class=wikitable', '{|class="wikitable sortable"'], ["{| class='a'  <!-- x -->", "{| class='a sortable'  <!-- x -->"], ['{| border=1 ', '{| border=1 class="sortable" ']]) {
    const on = T.setSortable(read(`${from}\n| a\n|}`), true);
    assert.equal(done(on), `${to}\n| a\n|}`);
    assert.ok(T.sortable(on));
  }
  assert.ok(!T.sortable(read('{| class="wikitable unsortable-x"\n|a\n|}')));
});
test('what cannot be edited safely is refused', () => {
  const error = (s) => T.parse(s).error;
  assert.equal(error('{|\n| a\n{|\n| b\n|}\n|}'), 'nested');
  assert.equal(error('{|\n|-\n{{Medal|a}}\n|-\n| a || b\n|}'), 'template');
  assert.equal(error('{|\n{{Header}}\n| a\n|}'), 'template');
  assert.equal(error('{|\n| a\n{{row|b|c}}\n|-\n| a || b || c\n|}'), 'template');
  assert.equal(error('{|\n| a\n{{!}} b\n|}'), 'template');
  assert.equal(error('{|\n| a {{!}}{{!}} b\n|}'), 'template');
  assert.equal(error('{|\n| a {{!!}} b\n|}'), 'template');
  assert.equal(error('{|\n| {{n/a|colspan=2}}\n|}'), 'template');
  assert.equal(error('{|\n| a\n{{end}}'), 'template');
  assert.equal(error('{|\n<includeonly>|-\n</includeonly>| a\n|}'), 'template');
  assert.equal(error('{|\n| a\n'), 'broken');
  assert.equal(error('{|\n text\n| a\n|}'), 'broken');
  assert.equal(error('{|\n|-\ntext\n| a\n|}'), 'broken');
  assert.equal(error('{|\n| [[a||b]]\n|}'), 'broken');
  assert.equal(error('{|\n|}'), 'broken');
});
test('the table around the cursor', () => {
  const a = TABLES['one cell per line'], text = `Intro\n\n:${a}\nText <!-- {| --> and\n{{Box|x=\n{|\n| a\n|}\n}}\n{|\n| a\n{|\n| b\n|}\n|}\nEnd\n{|\n| lost\n\n== Next ==\nMore`;
  const at = (s) => T.tableAt(text, text.indexOf(s));
  assert.equal(at('Intro'), null);
  const t = at('Brazil');
  assert.equal(text.slice(t.from, t.until), a);
  assert.equal(at('<!-- {|'), null);
  assert.equal(at('| a\n|}\n}}').error, 'template');
  assert.equal(at('| a\n{|').error, 'nested');
  assert.equal(at('| b\n').table.rows.length, 1);
  assert.equal(at('lost').error, 'broken');
  assert.equal(at('More'), null);
});
test('a new table gets lines of its own, outside templates', () => {
  const text = 'One two\n{{Box\n| a\n}} after\n\nEnd';
  const put = (s) => { const at = T.placeFor(text, text.indexOf(s)); return text.slice(0, at) + T.onOwnLine(text, at, 'TABLE') + text.slice(at); };
  assert.equal(put('two'), 'One two\nTABLE\n{{Box\n| a\n}} after\n\nEnd');
  assert.equal(put('| a'), 'One two\n{{Box\n| a\n}} after\nTABLE\n\nEnd');
  assert.equal(put('End'), text + '\nTABLE');
  assert.equal(put('\n\nEnd').includes('after\nTABLE\n\nEnd'), true);
});
test('cells from a spreadsheet', () => {
  assert.deepEqual(T.cellsIn('a\tb\r\n"x\ny"\t"say ""hi"""\r\n5" pipe\t\r\n'), [['a', 'b'], ['x\ny', 'say "hi"'], ['5" pipe', '']]);
  const t = read('{|\n! a !! b\n|-\n| 1 || 2\n|}');
  assert.equal(done(T.paste(t, 1, 1, [['x', 'y|z'], ['p\nq', '-1']])), '{|\n! a !! b !! \n|-\n| 1 || x || y&#124;z\n|-\n|  || p<br>q || -1\n|}');
  assert.equal(done(T.newTable([['A', 'B'], ['1', '-2']])), '{| class="wikitable"\n|-\n! A !! B\n|-\n| 1 || -2\n|}');
  assert.ok(T.isBlank(T.blankTable()));
  assert.equal(T.paste(read('{|\n| colspan=2 | a\n|-\n| b || c\n|}'), 0, 0, [['x', 'y']]), null);
  const many = Array.from({ length: 1000 }, (_, i) => [`${i}`, 'x', 'y']);
  assert.equal(T.paste(t, 0, 0, many).rows.length, 1000);
});

/** The wiki's own way, in short, for text without templates and links: rows of [header?, attributes, text]. */
function wiki(text) {
  const rows = []; let fresh = true, last = null;
  for (const raw of text.split('\n').slice(1)) {
    const line = raw.trim();
    if (line.startsWith('|}')) break;
    if (line.startsWith('|-')) { fresh = true; last = null; continue; }
    if (line.startsWith('|+')) { last = null; continue; }
    if (!/^[|!]/.test(line)) { if (last) last[2] += `\n${raw}`; continue; }
    const head = line[0] === '!';
    for (const c of (head ? line.slice(1).replaceAll('!!', '||') : line.slice(1)).split('||')) {
      const i = c.indexOf('|');
      last = [head, i < 0 ? '' : c.slice(0, i).trim(), i < 0 ? c : c.slice(i + 1)];
      if (fresh) { rows.push([]); fresh = false; }
      rows.at(-1).push(last);
    }
  }
  return rows.map((r) => r.map(([h, a, t]) => [h, a, t.trim()]));
}
test('any series of changes gives the same table on the wiki as in the grid', () => {
  let seed = 7;
  const rnd = (n) => { seed = (seed * 1103515245 + 12345) % 2147483648; return Math.floor((seed / 2147483648) * n); };
  const pick = (a) => a[rnd(a.length)], words = ['', 'a', '-5', '+1', 'x\ny', '}', 'wow!!', 'a|b', 'a||b', '! z', "''i''", '* a\n* b', 'p\n|-\nq'];
  for (let n = 0; n < 1500; n++) {
    let s = `{| class="wikitable"${pick(['', '\n|+ cap'])}`;
    const width = 1 + rnd(4);
    for (let r = 0, rows = 1 + rnd(4); r < rows; r++) {
      if (r || rnd(2)) s += pick(['\n|-', '\n|- class="r"', '\n\n|-\n|-----']);
      let line = '';
      for (let i = 0; i < width - (rnd(6) ? 0 : 1) || !i; i++) {
        const nl = !i || rnd(3) === 0 || line === '', sign = nl ? pick(['|', '|', '!']) : line === '!' ? pick(['!!', '||']) : '||';
        if (nl) line = sign;
        s += (nl ? '\n' : pick([' ', ''])) + sign + pick(['', '', ' style="x" |', ' rowspan=2 |', ' colspan="2" style="y"|']) + pick([' ', ' ', '']).padEnd(1, ' ') + pick(['a', 'bc', '', '9', 'd e']);
      }
    }
    s += pick(['\n|}', '\n\n|}']);
    const { table } = T.parse(s);
    assert.ok(table, s);
    assert.equal(T.write(table), s);
    let t = table, log = '';
    for (let k = rnd(8); k >= 0; k--) {
      const r = rnd(t.rows.length), i = rnd(t.rows[r].cells.length), c = rnd(T.layout(t).width);
      const [name, now] = pick([
        () => ['text', T.setText(t, r, i, pick(words))], () => ['head', T.setHead(t, [[r, i]], !t.rows[r].cells[i].head)], () => ['head row', T.setHead(t, T.inRow(t, r), !!rnd(2))],
        () => ['add row', T.addRow(t, rnd(t.rows.length + 1))], () => ['drop row', T.dropRow(t, r)], () => ['move row', T.moveRow(t, r, pick([-1, 1]))],
        () => ['add column', T.addColumn(t, rnd(T.layout(t).width + 1))], () => ['drop column', T.dropColumn(t, c)], () => ['move column', T.moveColumn(t, c, pick([-1, 1]))],
        () => ['paste', T.paste(t, r, c, [['k', 'l'], ['m', 'n']])], () => ['caption', T.setCaption(t, pick(['', 'c|d', 'e']))], () => ['fill', T.fillRow(t, r, c)],
      ])();
      log += `${name} ${r} ${i} ${c}; `;
      if (now) t = now;
      const out = done(t);
      const mine = t.rows.map((x) => x.cells.map((y) => [y.head, y.attrs.replace(/\|$/, '').trim(), y.text]));
      const theirs = wiki(out).map((x) => x.map(([h, a, y]) => [h, a, y.replaceAll('&#124;', '|').replaceAll('&#33;', '!')]));
      assert.deepEqual(theirs, mine, `${s}\n--- ${log}\n${out}`);
    }
  }
});
