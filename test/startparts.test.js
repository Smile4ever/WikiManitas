// node --test test/startparts.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { BLOCKS, arranged, hidden, step, usual } from '../src/startparts.js';
import { put } from '../src/bar.js';

const all = usual(['workbench', 'page', 'links', 'log', 'chat']);
test('the start screen as the app comes', () => {
  assert.deepEqual(all, [...BLOCKS, 'part:workbench', 'part:links', 'part:chat']);
  assert.deepEqual(arranged([], [], all), all);
});
test('what you hid stays away, also if that is everything', () => {
  const list = all.filter((x) => x !== 'part:links');
  assert.deepEqual(hidden(list, all), ['part:links']);
  assert.deepEqual(arranged(list, ['part:links'], all), list);
  assert.deepEqual(arranged([], all, all), []);
});
test('a part that is new in this version comes after the one it usually follows', () => {
  assert.deepEqual(arranged(['part:chat', 'part:workbench', 'task:4', ...BLOCKS], [], all), ['part:chat', 'part:workbench', 'part:links', 'task:4', ...BLOCKS]);
});
test('moving goes past what is in view, and keeps what is not', () => {
  const list = ['part:a', 'part:off', 'part:b', 'task:1'], seen = ['part:a', 'part:b', 'task:1'];
  assert.deepEqual(step(list, seen, 'part:b', -1).filter((x) => seen.includes(x)), ['part:b', 'part:a', 'task:1']);
  assert.deepEqual(step(list, seen, 'part:a', 1).filter((x) => seen.includes(x)), ['part:b', 'part:a', 'task:1']);
  assert.deepEqual(step(list, seen, 'part:b', 1), ['part:a', 'part:off', 'task:1', 'part:b']);
  assert.equal(step(list, seen, 'task:1', 1), list);
  assert.equal(step(list, seen, 'part:a', -1), list);
  assert.deepEqual(put(list, 'recipe:x').at(-1), 'recipe:x');
});
