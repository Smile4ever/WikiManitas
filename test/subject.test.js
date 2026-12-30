// node --test test/subject.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { subject } from '../src/subject.js';

test('a conversation is called after the page, not after its address', () => {
  assert.equal(subject('https://nl.wikipedia.org/w/index.php?title=Proces-verbaal&diff=2&oldid=1'), 'Proces-verbaal');
  assert.equal(subject('Klopt https://nl.wikipedia.org/wiki/Caf%C3%A9_(horeca)?'), 'Klopt Café (horeca)?');
  assert.equal(subject('https://nl.wikipedia.org/wiki/100%'), 'nl.wikipedia.org/wiki/100%');
  assert.equal(subject('https://www.example.org/news/'), 'example.org/news');
});
test('a long question stops between two words', () => {
  assert.equal(subject('Short question?'), 'Short question?');
  assert.equal(subject('What was discussed on the talk page of this article'), 'What was discussed on the talk page of…');
  assert.equal(subject('x'.repeat(50)), `${'x'.repeat(40)}…`);
});
