// node --test test/selected.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { findIn, projectOf, quoted, searchFor } from '../src/selected.js';

test('a search is one line and not too long', () => {
  assert.equal(searchFor('  a cup\n of\tcoffee '), 'a cup of coffee');
  const long = searchFor('coffee '.repeat(100));
  assert.ok(long.length <= 200 && long.endsWith('coffee'));
  assert.equal(searchFor('x'.repeat(500)).length, 200);
  assert.equal(searchFor(' \n '), '');
});
test('a rule gets exactly what was selected, or nothing', () => {
  assert.equal(findIn(' cofee  bean '), 'cofee  bean');
  assert.equal(findIn('$1 (a|b)*'), '$1 (a|b)*');
  assert.equal(findIn('one\ntwo'), '');
  assert.equal(findIn('cofee\n'), 'cofee');
  assert.equal(findIn('x'.repeat(251)), '');
});
test('a question to the AI quotes the text and leaves room for the question', () => {
  assert.equal(quoted('one  two \n\n three\n'), '"one two\nthree"\n\n');
  const long = quoted('x'.repeat(5000));
  assert.ok(long.length < 2010 && long.endsWith('…"\n\n'));
  assert.ok(quoted('😀'.repeat(3000)).isWellFormed());
});
test('a wiki by its name', () => {
  assert.equal(projectOf('nl.wikipedia.org'), 'Wikipedia');
  assert.equal(projectOf('www.wikidata.org'), 'Wikidata');
  assert.equal(projectOf('commons.wikimedia.org'), 'Wikimedia Commons');
  assert.equal(projectOf('wiki.example.org'), 'wiki.example.org');
});
