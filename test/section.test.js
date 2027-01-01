// node --test test/section.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { cutAt, fits, headings, inside, marksIn, narrow, sections } from '../src/section.js';
import { sectionOf } from '../src/summary.js';

const PAGE = `{{Infobox
| a = b
== No heading ==
}}
Intro<ref name="x">Source</ref>

== History ==
One.

=== Early ===
Two.<ref name="x" />
<!--
== Hidden ==
-->
<nowiki>
== Not this ==
</nowiki>

== History ==
Three.
== ''Links'' <!-- a --> == <!-- b -->
* [https://example.org]
`;
const names = (t) => sections(t).map((s) => s.name);
const cut = (n) => cutAt(PAGE, sections(PAGE)[n]);
const shown = (c, t = PAGE) => { const p = inside(c, t); return t.slice(p.from, p.until); };

test('headings in comments, templates and nowiki are none', () => {
  assert.deepEqual(names(PAGE), ['', 'History', 'Early', 'History', "''Links''"]);
  assert.deepEqual(names('== A ==\nx'), ['A']);
  assert.deepEqual(names('Only text'), []);
  assert.deepEqual(headings('=== a ==\n====== b ======\n=\n==').map((h) => [h.level, h.name]), [[2, '= a'], [6, 'b']]);
  // An unclosed template hides nothing.
  assert.deepEqual(names('{{a\n== B ==\n{{c}}'), ['', 'B']);
});
test('a section has its subsections, and not the blank lines after it', () => {
  assert.ok(shown(cut(0)).endsWith('Source</ref>'));
  assert.ok(shown(cut(1)).startsWith('== History ==\nOne.') && shown(cut(1)).endsWith('</nowiki>'));
  assert.ok(shown(cut(2)).startsWith('=== Early'));
  assert.equal(shown(cut(3)), '== History ==\nThree.');
  assert.ok(shown(cut(4)).endsWith('[https://example.org]'));
  for (const s of sections(PAGE)) { const c = cutAt(PAGE, s); assert.equal(c.head + shown(c) + c.tail, PAGE); }
});
test('the rest of the page stays as it is, also when the section is empty', () => {
  const c = cut(3), now = `${c.head}${c.tail}`;
  assert.equal(shown(c, now), '');
  assert.ok(names(now).includes("''Links''"));
  assert.equal(inside(c, `x${PAGE}`), null);
  assert.equal(inside(c, c.head), null);
  assert.equal(inside(null, PAGE), null);
});
test('marks move along', () => {
  const c = cut(3), i = PAGE.indexOf('Three'), marks = { about: PAGE, found: [[2, 3], [i, 5]] };
  assert.deepEqual(marksIn(c, marks).found, [[14, 5]]);
  assert.equal(marksIn(c, { ...marks, about: 'old' }), undefined);
});
test('only what changed is written', () => {
  for (const [a, b] of [['abcabc', 'abcXabc'], ['aaa', 'aa'], ['', 'x'], ['x', ''], ['same', 'same']]) { const [i, j, s] = narrow(a, b); assert.equal(a.slice(0, i) + s + a.slice(j), b); }
});
test('a tool that saw one section does not break footnotes elsewhere', () => {
  const c = { head: 'a<ref name=source1>x</ref><ref name="b" />', tail: '<ref name="c" />' };
  assert.ok(fits(c, '<ref>1</ref>', '<ref name="source2">1</ref>'));
  assert.ok(!fits(c, '<ref>1</ref>', '<ref name="source1">1</ref>'));
  assert.ok(!fits(c, '<ref name="b">1</ref>', ''));
  assert.ok(!fits(c, '<ref name="d">1</ref><ref name="c">1</ref>', '<ref name="d">1</ref><ref name="d" />'));
  assert.ok(fits(c, '<ref name="b">1</ref> ,', '<ref name="b">1</ref>,'));
});
test('the section in the summary', () => {
  assert.equal(sectionOf(PAGE, PAGE.replace('Three', 'Four')), 'History');
  assert.equal(sectionOf(PAGE, PAGE.replace('Two', 'Four')), 'Early');
  assert.equal(sectionOf(PAGE, PAGE.replace('== Not this', '== Nor this')), 'Early');
  assert.equal(sectionOf(PAGE, PAGE.replace('* [', '* x [')), 'Links');
  assert.equal(sectionOf(PAGE, PAGE.replace('Intro', 'Start')), '');
  assert.equal(sectionOf(PAGE, PAGE.replace('Three', 'Four').replace('One', 'Five')), '');
});
