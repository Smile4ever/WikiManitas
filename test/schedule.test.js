import { test } from 'node:test';
import assert from 'node:assert/strict';
import { register } from 'node:module';
// newtask.js also opens tabs; here only its rules matter.
register('data:text/javascript,' + encodeURIComponent(`export const resolve = (s, c, next) => /(shared|tabs)\\.svelte\\.js$|i18n\\.js$/.test(s) ? { url: 'data:text/javascript,export const call=0,say=0,open=0,t=0', shortCircuit: true } : next(s, c);`));
const { nameOf, quarryOf, rulesOf, shownValue, simpleRules, startPlan } = await import('../src/schedule.js');
const { rule } = await import('../src/newtask.js');

const fresh = { every: 'day', time: '03:00', hours: 6, days: [1], pages: 25 };
test('"Start now" runs once, and keeps the times you chose', () => {
  assert.deepEqual(startPlan({ ...fresh, pages: 5 }, fresh, false), { also: false, plan: { ...fresh, pages: 5, every: 'once', now: true } });
  // You chose another time, or it is a schedule that you already had.
  assert.deepEqual(startPlan({ ...fresh, time: '04:00' }, fresh, false), { also: true, plan: { ...fresh, time: '04:00' } });
  assert.equal(startPlan({ ...fresh, every: 'week', days: [1, 3] }, fresh, false).also, true);
  assert.equal(startPlan(fresh, fresh, true).also, true);
  // One time is over after this, also when you change it.
  assert.equal(startPlan({ ...fresh, every: 'once', date: '2020-01-01' }, fresh, true).plan.now, true);
});
test('a rule about an address or a link may change those', () => {
  const r = (find, more) => rule({ find, door: 'x', ...more });
  const of = (...x) => rulesOf(...x).map((y) => y.protect);
  assert.deepEqual(of([r('http://a.example'), r('[[Coffee]]'), r('recieve'), r('')]), ['no', 'no', '']);
  assert.deepEqual(of([r('[a]', { regex: true }), r('[[Coffee]]', { protect: 'yes' })]), ['', 'yes']);
  assert.deepEqual(of([r('[[Coffee]]')], [r('[[Coffee]]')]), ['']);
  // A group has no text to find itself; its subrules do the work.
  const group = r('', { sub: [r('a')] });
  assert.deepEqual(rulesOf([group, r('')], [group]), [group]);
  assert.equal(nameOf([r(''), r('a')]), 'a → x');
  assert.equal(nameOf([r('')]), '');
});
test('which tasks have rules to change here', () => {
  const plan = { source: 'quarry' };
  assert.ok(simpleRules({ rules: [rule({ find: 'a' })] }, plan));
  assert.ok(!simpleRules({ rules: [] }, plan) && !simpleRules(undefined, plan));
  assert.ok(!simpleRules({ rules: [rule({ find: 'a' })] }, { source: 'address' }));
  assert.ok(!simpleRules({ rules: [rule({ find: '(?<![\\w/?&]|[?&][\\w.-]*=)(?i:x)' })] }, plan));
});
test('sources', () => {
  assert.deepEqual([quarryOf(' 12 '), quarryOf('quarry:12'), quarryOf('https://quarry.wmcloud.org/query/1')], ['quarry:12', 'quarry:12', 'https://quarry.wmcloud.org/query/1']);
  assert.equal(shownValue({ source: 'quarry', value: 'quarry:12#1' }), '12#1');
  assert.equal(shownValue({ source: 'petscan', value: 'x'.repeat(200) }).length, 81);
  assert.equal(shownValue({ source: 'address', change: { old: 'a', new: 'b' } }), 'a → b');
  assert.equal(shownValue({ source: '' }), '');
});
