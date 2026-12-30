// node --test test/texts.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { fileText } from '../src/filetext.js';
import { linkAt, selectedUrl } from '../src/linkat.js';
import { placeNow } from '../src/place.js';
import { afterStep, atText, memoOf, noteAfterRevert, tagged, untagged } from '../src/summary.js';
import { blockPage, imageLink, momentIn, phrase, standardPhrase, useWording } from '../src/phrases.js';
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
  assert.deepEqual(['[[:en:Ghent]]', '[[commons:Gent]]', '[[wikt:gent]]', '[[Gent]]', '[[Alien: Isolation]]', '[[Categorie:Gent]]', '[[WP:Gent]]'].map(other), [true, true, true, false, false, false, false]);
});

test('a piece of the text after typing elsewhere', () => {
  const t = 'Een {{X}} twee', now = (is) => placeNow(t, is, 4, 9);
  assert.deepEqual(now(t), [4, 9]);
  assert.deepEqual(now('Nog een. ' + t), [13, 18]);
  assert.deepEqual(now(t + '.'), [4, 9]);
  assert.deepEqual(now('Een {{X}}! twee'), [4, 9]);
  assert.equal(now('Een {{Y}} twee'), null);
  assert.deepEqual(placeNow('ab', 'xab', 1, 1), [2, 2]);
});
test('a message after a revert is in the language of the wiki', () => {
  assert.equal(noteAfterRevert('nl', 'Gent').heading, 'Je wijziging in Gent');
  assert.equal(noteAfterRevert('de', 'Gent').heading, 'Deine Bearbeitung in Gent');
  assert.deepEqual(noteAfterRevert('tr', 'Gent'), { heading: 'Your edit to Gent', text: '' });
  for (const l of LANGUAGES) {
    const { heading, text } = noteAfterRevert(l, 'Gent');
    assert.ok(heading.includes('Gent') && text.includes('[[Gent]]'), l);
  }
});
const LANGUAGES = ['nl', 'en', 'de', 'fr', 'es', 'it', 'pt', 'pl', 'sv', 'ru', 'ja', 'zh', 'ar', 'id'];
test('summaries of the screens are in the language of the wiki', () => {
  assert.equal(phrase('nl', 'unlinked', 'A'), 'link A weg');
  assert.equal(phrase('nl', 'restored', '1 mei', 'X'), 'versie van 1 mei door X teruggezet');
  assert.equal(phrase('en', 'solved', 'A, B'), 'disambiguated: A, B');
  assert.equal(phrase('tr', 'unlinked', 'A'), 'A bağlantısı kaldırıldı');
  assert.equal(phrase('mt', 'undid', '1 May', 'X'), 'undid the edit of 1 May by X');
  // Your own words, and a language that stands in for another.
  useWording('mt', { standard: 'en', lines: [{ english: 'unlinked {0}', own: 'ħolqa {0} mneħħija' }, { english: 'disambiguated: {0}', own: '' }] });
  assert.equal(phrase('mt', 'unlinked', 'A'), 'ħolqa A mneħħija');
  assert.equal(phrase('mt', 'solved', 'A'), 'disambiguated: A');
  assert.equal(momentIn('zh-min-nan', '2026-05-01T12:00:00Z').slice(0, 3), 'May');
  useWording('zh-min-nan', { standard: 'en', lines: [{ english: 'unlinked {0}', own: 'x {0}' }] });
  assert.match(momentIn('zh-min-nan', '2026-05-01T12:00:00Z'), /^2026-05-01/);
  useWording('bs', { standard: 'hr', lines: [] });
  assert.equal(phrase('bs', 'unlinked', 'A'), 'uklonjena poveznica A');
  assert.equal(standardPhrase('hr', 'unlinked {0}'), 'uklonjena poveznica {0}');
  assert.equal(standardPhrase('hr', 'new article'), '');
  // A title with a dollar sign or a mark stays as it is.
  assert.equal(phrase('de', 'unlinked', '$& {1}'), 'Link $& {1} entfernt');
  for (const l of LANGUAGES) {
    for (const what of ['unlinked', 'solved']) assert.ok(phrase(l, what, 'QQ').includes('QQ'), `${l} ${what}`);
    for (const what of ['restored', 'undid']) assert.match(phrase(l, what, 'QQ', 'WW'), /QQ.*WW|WW.*QQ/, `${l} ${what}`);
    assert.match(momentIn(l, '2026-05-01T12:00:00Z'), /2026/, l);
  }
  // Not every code of a wiki is a language the computer knows.
  assert.match(momentIn('zh-classical', '2026-05-01T12:00:00Z'), /May/);
});
test('an image in the words of the wiki', () => {
  assert.equal(imageLink('nl', 'A.jpg', 'x'), '[[Bestand:A.jpg|mini|x]]');
  assert.equal(imageLink('en', 'A.jpg', ''), '[[File:A.jpg|thumb]]');
  assert.equal(imageLink('fr', 'A.jpg', 'x'), '[[Fichier:A.jpg|vignette|x]]');
  assert.equal(imageLink('tr', 'A.jpg', 'x'), '[[File:A.jpg|thumb|x]]');
});
test('the page to ask for a block, only where it is known', () => {
  assert.equal(blockPage('nl.wikipedia.org', true), 'Wikipedia:Verzoekpagina voor moderatoren/TABlok');
  assert.equal(blockPage('127.0.0.1', false), 'Wikipedia:Verzoekpagina voor moderatoren/RegBlok');
  assert.equal(blockPage('de.wikipedia.org', false), 'Wikipedia:Vandalismusmeldung');
  assert.equal(blockPage('tr.wikipedia.org', false), '');
});

test('files in other character sets', async () => {
  const read = (...b) => fileText(new Blob([new Uint8Array(b)]));
  assert.equal(await read(0x43, 0xe9), 'Cé');
  assert.equal(await read(0xef, 0xbb, 0xbf, 0x43, 0xc3, 0xa9), 'Cé');
  assert.equal(await read(0xff, 0xfe, 0x43, 0, 0xe9, 0), 'Cé');
  assert.equal(await read(), '');
});

test('the hashtag for text of the AI', () => {
  assert.equal(tagged('typo'), 'typo #AI');
  assert.equal(tagged('typo #AI'), 'typo #AI');
  assert.equal(tagged('x'.repeat(500)).length, 480);
  assert.equal(untagged('typo #AI'), 'typo');
  assert.equal(untagged('#AI'), '');
  assert.equal(untagged('about #AIDS'), 'about #AIDS');
  const step = (text, summary, substantive = true) => ({ text, summary, substantive });
  // Your own tools give none; the AI does, once, and it stays when you use a tool after it.
  let m = memoOf('ai-1', 'a');
  let s = afterStep(m, '', 'a', 'links', step('b', 'links'));
  assert.equal(s, 'links');
  s = afterStep(m, s, 'b', 'edit', step('c', 'shorter'));
  assert.equal(s, 'links; shorter #AI');
  s = afterStep(m, s, 'c', 'links', step('d', 'typo'));
  assert.equal(s, 'links; shorter; typo #AI');
  assert.equal(atText(m, s, 'c'), 'links; shorter #AI');
  assert.equal(atText(m, 'links; shorter #AI', 'b'), 'links');
  // Also behind a summary of your own, and gone again with Ctrl+Z.
  m = memoOf('ai-2', 'a');
  s = afterStep(m, 'mine', 'a', 'edit', step('b', 'shorter'));
  assert.equal(s, 'mine #AI');
  assert.equal(atText(m, s, 'a'), 'mine');
  // Text that you insert from an answer: the summary is still yours to write.
  m = memoOf('ai-3', 'a');
  assert.equal(untagged(afterStep(m, '', 'a', 'insert', step('b', ''))), '');
  assert.equal(m.ai, true);
});

test('a selected address can be opened', () => {
  const under = { url: 'https://a.be/x?full=true' };
  assert.deepEqual(selectedUrl('a.be/x', under), under);
  assert.deepEqual(selectedUrl(' https://b.be/y ', null), { url: 'https://b.be/y' });
  assert.deepEqual(selectedUrl('https://b.be/y|titel=T', null), { url: 'https://b.be/y' });
  for (const s of ['', 'word', 'see https://b.be/y now']) assert.equal(selectedUrl(s, null), null);
  assert.equal(selectedUrl('word', { title: 'word' }), null);
});
