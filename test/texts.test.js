// node --test test/texts.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { fileText } from '../src/filetext.js';
import { linkAt } from '../src/linkat.js';
import { singular, singularEnglish } from '../src/singular.js';

test('one thing is singular', () => {
  const e = singularEnglish;
  assert.equal(e('1 pages saved automatically. 1 pages are waiting for your review.'), '1 page saved automatically. 1 page is waiting for your review.');
  assert.equal(e('11 pages, 0.1 pages, 1,1 pages, 1 pages-x, 1 songs'), '11 pages, 0.1 pages, 1,1 pages, 1 pages-x, 1 songs');
  assert.equal(e('{0} new candidates in {1} categories.', [1, '1']), '{0} new candidate in {1} category.');
  assert.equal(e('{0} edits no longer fit your text.', [1]), '{0} edit no longer fits your text.');
  assert.equal(e('{0} pages', [21]), '{0} pages');
  assert.equal(singular("{0} pagina's zijn klaar.", [1]), '{0} pagina is klaar.');
});
test('links to other wikis', () => {
  const other = (s) => linkAt(s, 4).other;
  assert.deepEqual(['[[:en:Ghent]]', '[[commons:Gent]]', '[[wikt:gent]]', '[[Gent]]', '[[Alien: Isolation]]', '[[Categorie:Gent]]'].map(other), [true, true, true, false, false, false]);
});

test('files in other character sets', async () => {
  const read = (...b) => fileText(new Blob([new Uint8Array(b)]));
  assert.equal(await read(0x43, 0xe9), 'Cé');
  assert.equal(await read(0xef, 0xbb, 0xbf, 0x43, 0xc3, 0xa9), 'Cé');
  assert.equal(await read(0xff, 0xfe, 0x43, 0, 0xe9, 0), 'Cé');
  assert.equal(await read(), '');
});
