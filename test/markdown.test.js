// node --test test/markdown.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { blocks } from '../src/markdown.js';

test('text between backticks can be applied exactly as it is', () => {
  const r = blocks("Two versions:\n```wikitext\n'''Coffee''' is a [[drink]].\n\n* one\n== History ==\n```\nOr:\n```\nCoffee.\n```");
  assert.deepEqual(r.map((b) => b.kind), ['text', 'block', 'text', 'block']);
  assert.equal(r[1].text, "'''Coffee''' is a [[drink]].\n\n* one\n== History ==");
  assert.equal(r[3].text, 'Coffee.');
});
test('an answer that stops halfway or has an empty block', () => {
  assert.deepEqual(blocks('```\nCoffee'), [{ kind: 'block', text: 'Coffee' }]);
  assert.deepEqual(blocks('```\n\n```\nDone.').map((b) => b.kind), ['text']);
  assert.deepEqual(blocks('Write `x` here.')[0].parts.map((p) => p.kind), ['text', 'code', 'text']);
});
