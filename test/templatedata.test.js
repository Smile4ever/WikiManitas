import test from 'node:test';
import assert from 'node:assert/strict';
import { complete, documented, placeData, readData, unexplained } from '../src/templatedata.js';

const field = (name, fallback = '') => ({ name, fallback });
test('reads documentation', () => {
  assert.equal(readData('x'), null);
  assert.equal(readData('<templatedata>{oops}</templatedata>').data, null);
  assert.equal(readData('<templatedata>[1]</templatedata>').data, null);
  assert.deepEqual(readData('a<TemplateData>\n{"params": {"b": {"aliases": ["c"]}}}</TemplateData>d'), { from: 1, until: 68, data: { params: { b: { aliases: ['c'] } } } });
  assert.deepEqual([...documented({ params: { b: { aliases: ['c'] } } })], ['b', 'c']);
});
test('new documentation from the code', () => {
  const d = complete(null, [field('naam'), field('2'), field('1', 'x'), field('land', '{{{country|}}}')]);
  assert.deepEqual(d, { params: { naam: {}, 2: {}, 1: { default: 'x' }, land: {} }, paramOrder: ['naam', '2', '1', 'land'], format: 'inline' });
});
test('what people wrote stays', () => {
  const old = { description: { nl: 'Uitleg' }, params: { a: { description: 'Eigen', suggested: false }, b: { aliases: ['c'] } }, sets: [] };
  const before = JSON.stringify(old);
  const said = { template: 'Other', parameters: [{ name: 'a', label: 'A', description: 'Other', kind: 'date', example: '', suggested: true }, { name: 'd', label: 'D', description: 'New', kind: '', example: '5', suggested: true }, { name: 'z', label: 'Z' }] };
  const d = complete(old, [field('a'), field('c'), field('d')], said);
  assert.equal(JSON.stringify(old), before);
  assert.deepEqual(d, { description: { nl: 'Uitleg' }, params: { a: { label: 'A', description: 'Eigen', type: 'date', suggested: false }, b: { aliases: ['c'] }, d: { label: 'D', description: 'New', example: '5', suggested: true } }, sets: [] });
  assert.deepEqual(Object.keys(d), ['description', 'params', 'sets']);
  // A list of the order has to name every parameter.
  assert.deepEqual(complete({ params: { a: {} }, paramOrder: ['a'] }, [field('b')]).paramOrder, ['a', 'b']);
  assert.deepEqual(unexplained(old, ['a', 'b', 'c', 'd']), ['b', 'd']);
});
test('the place of the documentation', () => {
  const put = (t) => { const [a, b, x] = placeData(t, {}); return t.slice(0, a) + x + t.slice(b); };
  const block = '<templatedata>\n{}\n</templatedata>';
  assert.equal(put('x'), `x<noinclude>\n${block}\n</noinclude>`);
  assert.equal(put('x<noinclude>y</noinclude>'), `x<noinclude>y\n${block}\n</noinclude>`);
  assert.equal(put('a<templatedata>{"x":1}</templatedata>b<noinclude>y</noinclude>'), `a${block}b<noinclude>y</noinclude>`);
});
