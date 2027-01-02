import assert from 'node:assert/strict';
import { test } from 'node:test';
import { doesSomething } from '../src/taskconfig.js';

const nothing = {
  rules: [],
  templates: [],
  module: '',
  ...Object.fromEntries(
    ['fixes', 'category_added', 'category_removed', 'cat_replace', 'files', 'unlink'].map((k) => [k, ['']]),
  ),
  ...Object.fromEntries(['prepend', 'append', 'typo_page', 'ai_instruction', 'program'].map((k) => [k, ' '])),
};
test('a task without edits does nothing', () => {
  assert.ok(!doesSomething(null));
  assert.ok(!doesSomething(nothing));
  assert.ok(!doesSomething({ ...nothing, rules: [{ on: false, find: 'a', sub: [] }] }));
  assert.ok(!doesSomething({ ...nothing, module: 'code', module_on: false }));
});
test('one edit is enough', () => {
  for (const change of [
    { rules: [{ on: true, find: 'a', sub: [] }] },
    { dead_links: true },
    { module: 'code', module_on: true },
    { files: ['', 'A.jpg'] },
    { append: '[[Category:A]]' },
  ])
    assert.ok(doesSomething({ ...nothing, ...change }), JSON.stringify(change));
});
