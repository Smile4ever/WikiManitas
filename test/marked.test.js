import { test } from 'node:test';
import assert from 'node:assert/strict';
import { marked } from '../src/marked.js';
const yes = (line, ...words) => marked(line, new Set(words)).filter((p) => p.yes).map((p) => p.t);
test('marks whole words, whatever their case', () => {
  assert.deepEqual(yes('The Tram opened in 1999; trams too.', 'tram', '1999'), ['Tram', '1999']);
  assert.deepEqual(yes('Zürich, zurich', 'zürich'), ['Zürich']);
  assert.equal(marked('A < b & 😀 c', new Set(['b'])).map((p) => p.t).join(''), 'A < b & 😀 c');
  assert.deepEqual(marked('', new Set()), []);
});
test('marks Chinese and Japanese by two characters', () => {
  assert.deepEqual(yes('新しい路線は2024年に開業した。', '路線', '2024', '開業'), ['路線', '2024', '開業']);
});
