// node --test test/remind.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { dayAfter, toTell } from '../src/remind.js';

test('in a week, and in a month', () => {
  const at = (y, m, d) => new Date(y, m - 1, d, 23, 30);
  assert.equal(dayAfter(at(2026, 12, 28), 7), '2027-01-04');
  assert.equal(dayAfter(at(2026, 12, 31), 14), '2027-01-14');
  assert.equal(dayAfter(at(2026, 12, 5), 'month'), '2027-01-05');
  // A shorter month.
  assert.equal(dayAfter(at(2027, 1, 31), 'month'), '2027-02-28');
  assert.equal(dayAfter(at(2028, 1, 30), 'month'), '2028-02-29');
  // The clock changes in between.
  assert.equal(dayAfter(at(2027, 3, 25), 7), '2027-04-01');
});
test('each reminder is told once, and again after you postponed it', () => {
  const told = new Set(), a = { id: 1, due: '2027-01-08', now: true }, b = { id: 2, due: '2027-02-01', now: false };
  assert.deepEqual(toTell([a, b], told), [a]);
  assert.deepEqual(toTell([a, b], told), []);
  const later = { ...a, due: '2027-01-15' };
  assert.deepEqual(toTell([{ ...later, now: false }, b], told), []);
  assert.deepEqual(toTell([later, { ...b, now: true }], told), [later, { ...b, now: true }]);
});
