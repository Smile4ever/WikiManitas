import { test } from 'node:test';
import assert from 'node:assert/strict';
import { changedPoints, dealtWith, pointKey, sentencePoint, withPoints } from '../src/pointed.js';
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
test('an outdated sentence becomes a point with its proposal', () => {
  const item = { id: 4, sentence: 'It now has 3 shops.', updated: 'It had 3 shops in 2019.', reason: 'Old figure.', signal: 'now' };
  const a = sentencePoint(item, ' It had three shops in 2019. ', 'Updated');
  assert.deepEqual([a.quote, a.replace, a.summary, a.own, a.item], [item.sentence, 'It had three shops in 2019.', 'Updated', false, 4]);
  // Nothing to apply yet.
  assert.ok(!('replace' in sentencePoint({ ...item, updated: '' }, '', '')));
  assert.ok(!('replace' in sentencePoint(item, item.sentence, '')));
  assert.equal(sentencePoint({ ...item, updated: '' }, 'Mine.', '').own, true);
  // The same sentence again takes the place of the old point; the others stay.
  const other = p('Gent is saai.'), b = sentencePoint(item, 'Other.', '');
  assert.deepEqual(withPoints([b], [a, other]), [b, other]);
  assert.deepEqual(withPoints([b]), [b]);
});
