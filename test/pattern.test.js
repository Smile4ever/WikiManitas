import test from 'node:test';
import assert from 'node:assert/strict';
import { fits, fitsSite, globs } from '../src/pattern.js';

const page = 'https://nl.wikipedia.org/wiki/Gent';
test('patterns of extensions that fit a page', () => {
  for (const p of ['<all_urls>', '*://*/*', 'https://*/*', '*://*.wikipedia.org/*', '*://nl.wikipedia.org/wiki/*', 'https://*.nl.wikipedia.org/wiki/G*t']) assert.ok(fits(p, page), p);
});
test('a permission is for a whole site', () => {
  for (const p of ['<all_urls>', 'https://nl.wikipedia.org/', '*://*.wikipedia.org/w/api.php']) assert.ok(fitsSite(p, page), p);
  for (const p of ['http://nl.wikipedia.org/', 'https://wikipedia.org/wiki/Gent']) assert.ok(!fitsSite(p, page), p);
});
test('globs', () => {
  for (const g of ['*', '*/wiki/G?nt', 'https://nl.wikipedia.org/wiki/Gent']) assert.ok(globs(g, page), g);
  for (const g of ['*/wiki/G?', 'wiki', '*wikipedia?.org*']) assert.ok(!globs(g, page), g);
});
test('patterns that do not fit', () => {
  for (const p of ['http://*/*', '*://*.org.example/*', '*://wikipedia.org/*', '*://l.wikipedia.org/*', '*://nl.wikipedia.org/', '*://nl.wikipedia.org/wiki/.*', 'nonsense', '*://*pedia.org/*']) assert.ok(!fits(p, page), p);
  assert.ok(!fits('<all_urls>', 'file:///c:/x'));
});
