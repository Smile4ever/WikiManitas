// What every ready-made fact check has to tell the AI, and that the buttons lead to it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as F from '../src/factcheck.js';

test('a check on the web never rests on memory, and says what it did not check', () => {
  for (const x of [F.ARTICLE, F.NUMBERS, F.PEOPLE, F.selection('It opened in 1950.'), F.inChat('Fact check this article: Coffee')]) {
    assert.match(x, /Never rely on your memory/);
    assert.match(x, /Not finding a claim does not make it wrong/);
    assert.match(x, /what you did not check/);
    assert.doesNotMatch(x, /undefined/);
  }
  for (const x of [F.OUTDATED, F.inChat('What is outdated in this article: Coffee', true)]) assert.match(x, /planned did not necessarily happen/);
  assert.match(F.QUOTES, /Never write the words of a quotation from memory/);
});
test('the part and the question are in the instruction', () => {
  assert.match(F.selection('It opened in 1950.'), /"""\nIt opened in 1950\.\n"""/);
  assert.ok(F.inChat('Fact check this article: Coffee').startsWith('Fact check this article: Coffee\n'));
});
test('every check has a button in the editor', () => {
  const bar = readFileSync('src/EditorChat.svelte', 'utf8');
  for (const k of ['ARTICLE', 'NUMBERS', 'PEOPLE', 'QUOTES', 'ITSELF', 'OUTDATED']) assert.match(bar, new RegExp(`', ${k}\\]`));
});
