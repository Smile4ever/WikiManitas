import { test } from 'node:test';
import assert from 'node:assert/strict';
import { modelName } from '../src/models.js';
test('a model has one name, however the service writes it', () => {
  for (const id of ['claude-opus-5-6', 'claude-opus-5.6', 'anthropic/claude-opus-5.6']) assert.equal(modelName(id), 'Claude Opus 5.6');
  assert.equal(modelName('~recursive/flint-latest:free'), 'Flint');
});
test('a model that is not in the lists keeps its own name', () => {
  for (const id of ['gemma4:12b', 'z-ai/glm-5.3', '']) assert.equal(modelName(id), id);
});
