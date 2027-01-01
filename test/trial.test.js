import { test } from 'node:test';
import assert from 'node:assert/strict';
import { reviewed, verdict } from '../src/trial.js';
const trial = (x) => ({ right: 0, changed: 0, wrong: 0, open: [], old: false, ...x });
test('advises only after the whole trial', () => {
  assert.equal(verdict(null), '');
  assert.equal(verdict(trial({ right: 9, wrong: 1, open: [4] })), 'open');
  assert.equal(verdict(trial({ right: 10 })), 'good');
  assert.equal(verdict(trial({ right: 9, changed: 1 })), 'look');
  assert.equal(verdict(trial({ right: 9, wrong: 1 })), 'look');
});
test('does not count for other edits', () => {
  assert.equal(verdict(trial({ right: 10, old: true })), 'old');
  // Changed in step 2, and not saved yet.
  assert.equal(verdict(trial({ right: 10 }), true), 'old');
});
test('counts what is reviewed', () => assert.deepEqual(reviewed(trial({ right: 2, changed: 1, wrong: 1, open: [7, 8] })), [4, 6]));
