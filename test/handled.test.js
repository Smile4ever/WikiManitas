import test from 'node:test';
import assert from 'node:assert/strict';
import { isHandled, settle } from '../src/handled.js';

test('stays away until there is more, or something else', () => {
  const seen = { n: 3, mark: 'a' };
  assert.ok(isHandled(seen, { n: 3, mark: 'a' }) && isHandled(seen, { n: 1, mark: 'a' }));
  assert.ok(!isHandled(seen, { n: 4, mark: 'a' }) && !isHandled(seen, { n: 3, mark: 'b' }) && !isHandled(undefined, { n: 1 }));
});
test('what became less and then more comes back', () => {
  let list = { notices: { n: 5, mark: '' }, p1: { n: 0, mark: 'x' }, t1: { n: 2, mark: '' } };
  list = settle(list, [{ key: 'notices', n: 1 }, { key: 'p1', mark: 'y' }], (k) => k !== 't1');
  // The page changed, and the tasks were not fetched.
  assert.deepEqual(list, { notices: { n: 1, mark: '' }, t1: { n: 2, mark: '' } });
  assert.deepEqual(settle(list, [], () => true), {});
});
