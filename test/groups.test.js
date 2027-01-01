import test from 'node:test';
import assert from 'node:assert/strict';
import { visible } from '../src/groups.js';

test('hidden characters are visible', () => {
  assert.equal(visible('10 km é [[Coffee]]'), '10 km é [[Coffee]]');
  assert.equal(visible('a\nb'), 'a↵\nb');
  assert.equal(visible('\u200E'), '‹U+200E›');
  assert.equal(visible('10\u00A0km\t'), '10‹U+00A0›km‹U+0009›');
});
