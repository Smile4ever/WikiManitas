// node --test test/help.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { named } from '../src/help.js';

test('names in the answer of the AI are those on the screen', () => {
  const nl = (x) => ({ Settings: 'Instellingen', 'Find five': 'Zoek vijf $&' })[x] ?? x;
  assert.equal(named('Click {{Settings}}, then "{{ Find five }}".', nl), 'Click "Instellingen", then "Zoek vijf $&".');
  assert.equal(named('No name: {{Unknown}} and {x}.', nl), 'No name: "Unknown" and {x}.');
});
