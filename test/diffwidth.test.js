import { test } from 'node:test';
import assert from 'node:assert/strict';
import { tooNarrow } from '../src/diffwidth.js';
test('two columns only where there is room', () => {
  assert.equal(tooNarrow(900), false);
  assert.equal(tooNarrow(360), true);
  // A scroll bar more or less does not make it jump.
  assert.equal(tooNarrow(575, true), true);
  assert.equal(tooNarrow(575, false), false);
  assert.equal(tooNarrow(600, true), false);
  // A tab that is not on the screen keeps what it had.
  assert.equal(tooNarrow(0, true), true);
  assert.equal(tooNarrow(0), false);
});
