// node --test test/bar.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { START, layout, put, takenOut } from '../src/bar.js';

test('the bar as it was, with the buttons of extensions after the room', () => {
  assert.deepEqual(layout([], [], [], ['tabs']), START);
  assert.deepEqual(layout([], [], ['ext:a', 'ext:b'], ['tabs']), ['back', 'forward', 'tabs', 'goto', 'space:1', 'ext:a', 'ext:b', 'aihelp', 'shortcuts', 'settings', 'message', 'account', 'mode']);
  assert.deepEqual(layout(['tabs', 'mode'], START, ['ext:a'], ['tabs']), ['tabs', 'mode', 'ext:a']);
});
test('what you took out stays away, and what is new gets its usual place', () => {
  const list = START.filter((x) => x !== 'shortcuts'), off = takenOut(list, [], []);
  assert.deepEqual(off, ['shortcuts']);
  assert.deepEqual(layout(list, off, ['ext:a'], ['tabs']), ['back', 'forward', 'tabs', 'goto', 'space:1', 'ext:a', 'aihelp', 'settings', 'message', 'account', 'mode']);
  // A later version has a button that this list does not know.
  assert.deepEqual(layout(['mode', 'tabs', 'goto', 'settings', 'account'], ['shortcuts'], [], ['tabs']), ['back', 'forward', 'mode', 'tabs', 'goto', 'aihelp', 'settings', 'message', 'account']);
  // An extension that is switched off for now keeps what you chose.
  assert.deepEqual(takenOut(START, ['ext:a'], []), ['ext:a']);
  assert.deepEqual(takenOut([...START, 'ext:a'], ['ext:a'], ['ext:a']), []);
});
test('the tabs are always there', () => {
  assert.deepEqual(layout(['settings'], START, [], ['tabs']), ['tabs', 'settings']);
});
test('moving and adding', () => {
  assert.deepEqual(put(['a', 'b', 'c'], 'c', 'a'), ['c', 'a', 'b']);
  assert.deepEqual(put(['a', 'b', 'c'], 'a', undefined), ['b', 'c', 'a']);
  assert.deepEqual(put(['a', 'b'], 'a', 'a'), ['a', 'b']);
  assert.deepEqual(put(['a', 'space:1', 'b'], 'space', 'a'), ['space:2', 'a', 'space:1', 'b']);
});
