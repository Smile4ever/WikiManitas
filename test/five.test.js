import { test } from 'node:test';
import assert from 'node:assert/strict';
import { improved } from '../src/five.js';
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
