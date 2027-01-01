import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EMPTY, KINDS, added, improved, kindsOn, rest, resumed } from '../src/five.js';
test('changes only the link that was meant', () => {
  const x = { kind: 'meaning', old: 'A [[Mercury]] and a [[Mercury]].', raw: '[[Mercury]]', nr: 1, label: 'Mercury' };
  assert.equal(improved(x, 'Mercury (planet)'), 'A [[Mercury]] and a [[Mercury (planet)|Mercury]].');
  assert.equal(improved({ ...x, nr: 2 }, 'Mercury (planet)'), null);
  assert.equal(improved(x, ''), null);
  assert.equal(improved({ ...x, nr: 0, label: 'Freddie Mercury' }, 'Freddie Mercury'), 'A [[Freddie Mercury]] and a [[Mercury]].');
});
test('puts the line you repaired back in its place', () => {
  const x = { kind: 'markup', old: "One.\nAn ''x.\nTwo.", line: "An ''x." };
  assert.equal(improved(x, "An ''x''."), "One.\nAn ''x''.\nTwo.");
  assert.equal(improved(x, "An ''x."), null);
  // A line stays one line, and $& is ordinary text.
  assert.equal(improved(x, 'An\n$&.'), 'One.\nAn $&.\nTwo.');
});
test('one kind always stays on', () => {
  assert.deepEqual(kindsOn(['']), KINDS);
  assert.deepEqual(kindsOn(['deadlink', 'gone']), ['description', 'meaning', 'orphan', 'markup']);
  assert.deepEqual(kindsOn(KINDS), KINDS);
});
test('goes on with what an interrupted search had found', () => {
  const x = (title, kind = 'markup') => ({ kind, title });
  const found = { subject: 'tea', kinds: ['markup'], ai: true, list: [x('A'), x('B')] };
  assert.equal(resumed(null, null), null);
  assert.equal(resumed({ list: [] }, { list: [] }), null);
  assert.deepEqual(resumed(null, found), { ...EMPTY, ...found, interrupted: true });
  // A round of an older version, without the new fields.
  const old = { list: [x('A'), x('C')], nr: 1, done: [{ title: 'A' }], advice: null, ai: false, marks: null };
  assert.equal(resumed(old, null), old);
  const r = resumed(old, found);
  assert.deepEqual([r.list.map((y) => y.title), r.nr, r.done.length, r.interrupted], [['A', 'C', 'B'], 1, 1, true]);
  // One that you finished makes room.
  assert.deepEqual(resumed({ ...old, nr: 2 }, found).list, found.list);
  // With five there is no need to go on.
  assert.equal(resumed(null, { ...found, list: [...'ABCDE'].map((t) => x(t)) }).interrupted, false);
  // What the AI worked out stays as it is.
  const worked = { ...old, advice: [{}, {}] };
  assert.equal(resumed(worked, found), worked);
});
test('knows what is left and what is new', () => {
  const a = { kind: 'markup', title: 'A' }, b = { kind: 'meaning', title: 'A' };
  assert.deepEqual(rest({ list: [a, b], nr: 1 }), [b]);
  assert.deepEqual(rest(null), []);
  assert.deepEqual(added([a], [{ ...a }, b]), [b]);
});
