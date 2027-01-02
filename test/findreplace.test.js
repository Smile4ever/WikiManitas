import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hitsIn, instead, patternOf } from '../src/findreplace.js';

const all = (text, find, door, { regex = true, exact = false, part } = {}) => {
  const pattern = patternOf(find, regex, exact);
  return hitsIn(text, pattern, part).map((hit) => instead(text, hit, pattern, door));
};
test('ordinary text has no special signs, and upper case counts only if you say so', () => {
  assert.deepEqual(hitsIn('a.b A.B axb', patternOf('a.b', false, false)), [
    [0, 3],
    [4, 3],
  ]);
  assert.deepEqual(hitsIn('a.b A.B axb', patternOf('a.b', false, true)), [[0, 3]]);
});
test('a regular expression that is not valid gives undefined', () => {
  assert.equal(patternOf('(', true, false), undefined);
  assert.ok(patternOf('\\p{L}', true, false).unicode);
  // Not valid in the strict way, but people write it.
  assert.ok(patternOf('a\\-b', true, false).test('a-b'));
});
test('only the part that counts is searched', () => {
  assert.deepEqual(hitsIn('tea tea tea', patternOf('tea', false, false), { from: 3, until: 8 }), [[4, 3]]);
});
test('groups, the whole match and a dollar sign in the replacement', () => {
  assert.deepEqual(all('1 cup', '(\\d) (?<what>\\w+)', '$2: $1, $<what>, ${what}, $0, $$1, $3'), [
    'cup: 1, cup, cup, 1 cup, $1, ',
  ]);
});
test('the start of a line still fits when one place is replaced', () => {
  assert.deepEqual(all('a\nba\na', '^(a)', '[$1]'), ['[a]', '[a]']);
});
