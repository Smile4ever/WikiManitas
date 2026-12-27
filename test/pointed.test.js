import { test } from 'node:test';
import assert from 'node:assert/strict';
import { changedPoints, dealtWith, pointKey } from '../src/pointed.js';
const p = (quote) => ({ kind: 'neutrality', text: 'x', quote });
const e = (old, state) => ({ old, state });
test('a point is dealt with once its edits are decided and one is applied', () => {
  const [a, b] = [p('Brugge is de mooiste stad van het land.'), p('Gent is saai.')];
  const now = (...edits) => dealtWith([{ points: [a, b], edits }]);
  assert.deepEqual(now(e('de mooiste stad', 'applied'), e('Gent is saai.', 'open')), { [pointKey(a)]: true, [pointKey(b)]: false });
  assert.equal(now(e('de mooiste stad', 'applied'), e('van het land.', 'open'))[pointKey(a)], false);
  assert.equal(now(e('de mooiste stad', 'refused'))[pointKey(a)], false);
  // An edit that begins in the quote and goes on after it.
  assert.equal(now(e('stad van het land. Er wonen', 'applied'))[pointKey(a)], true);
  assert.deepEqual(now(e('Iets anders helemaal.', 'applied')), {});
});
test('one point has all edits of its answer, and turns without points do nothing', () => {
  const a = p('');
  assert.deepEqual(dealtWith([{ edits: [e('a', 'applied')] }, { points: [a], edits: [e('b', 'applied')] }]), { [pointKey(a)]: true });
});
test('the AI can say which point an edit is for', () => {
  const [a, b] = [p(''), p('Gent is saai.')], edits = [{ ...e('x', 'applied'), point: pointKey(a) }, e('y', 'open')];
  assert.deepEqual(dealtWith([{ points: [a], edits }]), { [pointKey(a)]: true });
  assert.deepEqual(dealtWith([{ points: [a, b], edits }]), { [pointKey(a)]: true });
});
test('the AI ticks, reopens and adds points', () => {
  const [a, b, c] = [{ ...p('A'), ready: true }, p('B'), p('C')], now = [b, a, c];
  const r = changedPoints(now, [a, b], { done: [2, 9], reopen: [1], add: [{ text: 'n', quote: '', instruction: '' }] });
  assert.deepEqual(r.map((x) => [x.quote, !!x.ready]), [['B', true], ['A', false], ['C', false], ['', false]]);
  assert.equal(r[3].kind, 'chat');
  assert.equal(changedPoints(r, [], { add: [{ text: 'n', quote: '', instruction: '' }] }).length, 4);
});
