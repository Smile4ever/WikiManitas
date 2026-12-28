// node --test test/visits.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { forget, next, start, visit } from '../src/visits.js';

const p = (tab, place = '') => ({ tab, place });
const go = (...all) => all.reduce((h, x) => visit(h, x), start());
test('back, forward, and somewhere else', () => {
  let h = go(p(1), p(2), p(2), p(3));
  assert.equal(h.list.length, 3);
  assert.deepEqual([next(h, -1).tab, next(h, 1)], [2, undefined]);
  h = { ...h, at: 1 };
  // Arriving where Back leads is no new visit.
  assert.equal(visit(h, p(2)), h);
  assert.equal(next(h, 1).tab, 3);
  h = visit(h, p(4));
  assert.deepEqual([next(h, 1), h.list.map((x) => x.tab)], [undefined, [1, 2, 4]]);
});
test('a page that is still opening is one place, and another one in the same tab is a second', () => {
  let h = visit(go(p(1), p(2)), p(2, 'a'), true);
  assert.deepEqual(h.list, [p(1), p(2, 'a')]);
  h = visit(h, p(2, 'b'));
  assert.equal(next(h, -1).place, 'a');
});
test('a closed tab is gone, also from the middle', () => {
  const h = forget(go(p(1), p(2), p(1), p(3)), 2);
  assert.deepEqual([h.list.map((x) => x.tab), h.at], [[1, 3], 1]);
  assert.deepEqual(forget(go(p(1), p(2)), 2), { list: [p(1)], at: 0 });
  assert.deepEqual(forget(go(p(2)), 2), start());
});
