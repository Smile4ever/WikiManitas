// node --test test/carried.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { ofWindow, putKept } from '../src/carried.js';

const storage = (o) => ({ all: { ...o }, getItem(n) { return this.all[n] ?? null; }, setItem(n, v) { this.all[n] = v; } });
test('only these three go along', () => {
  assert.deepEqual(ofWindow(storage({ sound: '1', snippets: '["a"]', 'tabs-width': '300', token: 'x' })), { sound: '1', snippets: '["a"]' });
});
test('pieces of text are added to those you have', () => {
  const s = storage({ snippets: '["a","b"]', notify: '0' });
  putKept(s, { snippets: '["b","c"]', sound: '1', token: 'x' });
  assert.deepEqual(s.all, { snippets: '["a","b","c"]', notify: '0', sound: '1' });
  const t = storage({ snippets: 'broken' });
  putKept(t, { snippets: '["c"]' }); putKept(t, null);
  assert.deepEqual(t.all, { snippets: '["c"]' });
});
