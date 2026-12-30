import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PARTS, compose, partsOf } from '../src/improve.js';

test('the instruction holds the chosen parts and nothing else', () => {
  const t = compose(['markup', 'language'], ' Use British spelling. ');
  assert.ok(t.includes(PARTS.language) && t.includes(PARTS.markup) && !t.includes(PARTS.sources));
  assert.deepEqual(partsOf(t), { parts: ['language', 'markup'], more: 'Use British spelling.' });
  assert.deepEqual(partsOf(compose(Object.keys(PARTS))), { parts: Object.keys(PARTS), more: '' });
});
test('an instruction that you changed yourself is left alone', () => {
  assert.equal(partsOf('Correct the spelling.'), null);
  assert.equal(partsOf(compose(['language']).replace('spelling', 'commas')), null);
  assert.equal(compose([]), '');
});
