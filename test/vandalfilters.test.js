import { test } from 'node:test';
import assert from 'node:assert/strict';
import { clean, inUse, keep, kept } from '../src/vandalfilters.js';
const NONE = { days: null, edits: null, removed: null, added: null, tags: [], category: '', deep: true };
test('takes only usable values', () => {
  assert.deepEqual(clean(), NONE);
  assert.deepEqual(clean(null), NONE);
  assert.deepEqual(clean({ days: 0, edits: '', removed: -5, added: 'x', tags: 'x', category: 3 }), NONE);
  // The core only reads whole numbers.
  assert.equal(clean({ days: 7.9 }).days, 7);
  assert.equal(clean({ added: 1e12 }).added, 1e6);
  assert.deepEqual(clean({ tags: ['a', 'a', '', 'b', 'c', 'd', 'e', 'f'] }).tags, ['a', 'b', 'c', 'd', 'e']);
  assert.equal(clean({ deep: false }).deep, false);
});
test('says which filters are on', () => {
  assert.deepEqual(inUse({ ...NONE, category: '  ' }), []);
  assert.deepEqual(inUse({ days: 30, edits: 50, tags: ['a'], removed: 500, category: 'Coffee' }), ['new', 'tags', 'size', 'category']);
});
test('remembers per wiki, and forgets what is off', () => {
  const store = new Map();
  globalThis.localStorage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v), removeItem: (k) => store.delete(k) };
  keep('en.wikipedia.org', { category: 'Coffee' });
  assert.equal(kept('en.wikipedia.org').category, 'Coffee');
  assert.deepEqual(kept('nl.wikipedia.org'), NONE);
  keep('en.wikipedia.org', NONE);
  assert.equal(store.size, 0);
  store.set('vandalism-filters x', '{broken');
  assert.deepEqual(kept('x'), NONE);
});
