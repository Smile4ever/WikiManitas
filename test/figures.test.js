// node --test test/figures.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { arrange, ticks, weeksUntil } from '../src/figures.js';

const cell = (week, wiki, kind, state, n) => ({ week, wiki, kind, state, n });
const cells = [
  cell('2026-10-05', 'big', 'vandalism', 'there', 50),
  cell('2026-12-21', 'en', 'hand', 'there', 3), cell('2026-12-21', 'en', 'task', 'gone', 2),
  cell('2027-01-04', 'fr', 'task', 'others', 4), cell('2027-01-04', 'en', 'task', 'open', 1),
];
const weeks = weeksUntil('2027-01-04', 3);

test('weeks without edits are there too', () => {
  assert.deepEqual(weeks, ['2026-12-21', '2026-12-28', '2027-01-04']);
  const { parts, rows, total } = arrange(cells, 'kind', weeks);
  assert.deepEqual(parts, [{ key: 'hand', colour: 0, n: 3 }, { key: 'task', colour: 1, n: 7 }]);
  assert.deepEqual(rows.map((r) => [r.parts, r.total]), [[[3, 2], 5], [[0, 0], 0], [[0, 5], 5]]);
  assert.equal(total, 10);
});
test('what is not known stays apart from what is still there', () => {
  assert.deepEqual(arrange(cells, 'state', weeks).parts.map((p) => [p.key, p.n]), [['there', 3], ['others', 4], ['open', 3]]);
});
test('a wiki keeps its colour in another period, and small ones go together', () => {
  assert.deepEqual(arrange(cells, 'wiki', weeks).parts.map((p) => [p.key, p.colour]), [['en', 1], ['fr', 2]]);
  const many = Array.from({ length: 8 }, (_, i) => cell(weeks[0], `w${i}`, 'hand', 'there', 10 - i));
  assert.deepEqual(arrange(many, 'wiki', weeks).parts.at(-1), { key: 'other', colour: 'rest', n: 5 + 4 + 3 });
});
test('edits from outside the app are on top, in grey', () => {
  const both = [cell(weeks[0], 'en', 'other', 'there', 9), cell(weeks[0], 'en', 'hand', 'there', 1)];
  assert.deepEqual(arrange(both, 'kind', weeks).parts, [{ key: 'hand', colour: 0, n: 1 }, { key: 'other', colour: 'rest', n: 9 }]);
});
test('lines of the chart are whole numbers', () => {
  for (const most of [0, 1, 2, 3, 7, 10, 11, 99, 100, 101, 2500]) {
    const t = ticks(most);
    assert.ok(t[0] === 0 && t.at(-1) >= most && t.at(-1) > 0 && t.every(Number.isInteger), `${most}: ${t}`);
  }
  assert.deepEqual([ticks(3), ticks(7), ticks(30)], [[0, 2, 4], [0, 4, 8], [0, 20, 40]]);
});
