import { test } from 'node:test';
import assert from 'node:assert/strict';
import { called, copied, looser } from '../src/rulesets.js';
const rule = (x) => ({ find: 'a', door: 'b', protect: '', in_template: '', sub: [], ...x });
const set = (protecting, ...rules) => ({ protecting, archives: true, rules });
test('a rule keeps the protection it had', () => {
  const s = set(true, rule(), rule({ protect: 'no' }), rule({ in_template: 'Infobox' }));
  assert.deepEqual(copied(s, { protecting: true }), s.rules);
  assert.deepEqual(copied(s, { protecting: false }).map((r) => r.protect), ['yes', 'no', '']);
  assert.equal(copied(set(false, rule()), { protecting: true })[0].protect, 'no');
  // The set itself stays as it is.
  assert.equal(s.rules[0].protect, '');
});
test('says when archive links are no longer left alone', () => {
  assert.equal(looser(set(true), { archives: false }), true);
  assert.equal(looser(set(true), { archives: true }), false);
  assert.equal(looser({ ...set(true), archives: false }, { archives: false }), false);
});
test('finds a name in other capitals', () => {
  const sets = [{ id: 1, name: 'École' }];
  assert.equal(called(sets, ' école ')?.id, 1);
  assert.equal(called(sets, 'Typos'), undefined);
});
