// node --test test/diff.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { diff } from '../src/diff.js';

const all = (r, k) => r.map((x) => x[k]).join('');
const marked = (r) => r.filter((x) => x.w).map((x) => x.t);

test('gives both texts back, whatever they are', () => {
  const signs = ['a', 'b', 'c', ' ', ' ', '.', 'é', '😀'], some = () => Array.from({ length: Math.random() * 16 }, () => signs[Math.floor(Math.random() * signs.length)]).join('');
  for (let k = 0; k < 5000; k++) {
    const [a, b] = [some(), some()], r = diff(a, b);
    assert.deepEqual([all(r.old, 't'), all(r.updated, 't'), all(r.changes, 'old'), all(r.changes, 'updated')], [a, b, a, b]);
  }
});
test('marks one word in a very long paragraph', () => {
  const long = 'Een zin over [[Gent]] en meer. '.repeat(1000), r = diff(`${long}oud ${long}`, `${long}nieuw ${long}`);
  assert.deepEqual([marked(r.old), marked(r.updated)], [['oud'], ['nieuw']]);
});
test('marks the whole middle when that is too large to compare', () => {
  const r = diff(`x ${'a '.repeat(3000)}y`, `x ${'b '.repeat(3000)}y`);
  assert.equal(marked(r.old).length, 1);
  assert.equal(all(r.updated, 't'), `x ${'b '.repeat(3000)}y`);
});
