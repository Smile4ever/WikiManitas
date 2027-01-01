import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hasTemplate, templateLink } from '../src/templatelink.js';
const NL = 'https://nl.wikipedia.org';
test('a script that puts a template on top of a page', () => {
  // The link of User:Smile4ever/SpeedyNuweg.js.
  const href = `/w/index.php?title=Overleg:Patrick_Janssens&action=edit&preload=${encodeURIComponent('Nuweg|Afgehandelde botmelding')}`;
  const to = { title: 'Overleg:Patrick Janssens', top: 'Nuweg|Afgehandelde botmelding' };
  assert.deepEqual(templateLink(href, NL), to);
  assert.deepEqual(templateLink(NL + href, NL), to);
  assert.equal(templateLink(`https://example.org${href}`, NL), null);
});
test('other links stay what they were', () => {
  for (const q of ['title=A&action=edit', 'title=A&action=edit&preload=Template:B', 'title=A&preload=B%7Cc', 'action=edit&preload=B%7Cc', 'title=A&action=edit&preload=B%7Cc%7D%7D%0Amore', 'title=A&action=edit&preload=%7Cc'])
    assert.equal(templateLink(`/w/index.php?${q}`, NL), null, q);
  assert.equal(templateLink('http://[', NL), null);
});
test('a template that is already there', () => {
  const top = 'Nuweg|Afgehandelde botmelding';
  for (const t of ['{{nuweg|x}}', 'a\n{{ Nuweg }}', '{{Nuweg\n|x}}']) assert.ok(hasTemplate(t, top), t);
  for (const t of ['', 'Nuweg', '{{Nuweg2|x}}', '[[Nuweg]]']) assert.ok(!hasTemplate(t, top), t);
  assert.ok(hasTemplate('{{In_use (a)|x}}', 'in use (a)|y'));
});
