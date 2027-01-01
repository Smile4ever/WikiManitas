// node --test test/recipes.test.js. The core reads the same examples, and looks at what the edits do.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { RECIPES, taskOf } from '../src/recipes.js';

const examples = JSON.parse(readFileSync(new URL('recipes.json', import.meta.url), 'utf8'));
test('every recipe makes the task of its example', () => {
  for (const { id, values, name, source, config } of examples) assert.deepEqual(taskOf(id, values), { name, source, config }, id);
  for (const r of RECIPES) assert.ok(r.own || examples.some((x) => x.id === r.id), `no example for ${r.id}`);
  assert.equal(new Set(RECIPES.map((r) => r.id)).size, RECIPES.length);
});
test('names of namespaces of the wiki', () => {
  assert.equal(taskOf('deadlinks', { category: 'catégorie:Ponts' }, { 14: ['Catégorie'] }).name, 'Ponts');
  assert.equal(taskOf('disambiguation', { title: 'Foo: bar' }).name, 'Foo: bar');
  assert.equal(taskOf('gone', { site: 'news.example.co.uk' }).config.gone_until, '');
});
test('what cannot be right makes no task', () => {
  for (const [id, values] of [
    ['category', { old: 'A', new: 'A' }], ['category', { old: 'A > B', new: 'C' }], ['category', { old: 'Category:', new: 'C' }], ['image', { old: 'A.jpg', new: '' }],
    ['parameter', { template: 'X', old: 'a', new: 'b=c' }], ['spelling', { old: 'a', new: ' ' }], ['without', { category: 'A|B', template: 'X' }],
    ['gone', { site: 'example' }], ['gone', { site: 'example.org/news' }], ['gone', { site: 'example.org', until: '12' }], ['gone', { site: '', until: '2012' }],
  ]) assert.ok(taskOf(id, values).error, `${id} ${JSON.stringify(values)}`);
});
