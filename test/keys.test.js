// node --test test/keys.test.js
import assert from 'node:assert/strict';
import test from 'node:test';
import { ACTIONS, chosen, isSingle, keysOf, owner, quiet, refused, shownKeys, usual, usualLetter, withKeys } from '../src/keys.js';

const e = (key, code, mods = '') => ({ key, code, ctrlKey: /c/.test(mods), altKey: /a/.test(mods), shiftKey: /s/.test(mods), metaKey: /m/.test(mods), getModifierState: () => /g/.test(mods) });
const pc = { mac: false }, mac = { mac: true };

test('the keys of an event', () => {
  for (const [event, keys] of [
    [e('k', 'KeyK', 'c'), 'Ctrl+K'], [e('K', 'KeyK', 'cs'), 'Ctrl+Shift+K'], [e('k', 'KeyK', 'm'), 'Ctrl+K'],
    [e('F5', 'F5'), 'F5'], [e('F2', 'F2', 's'), 'Shift+F2'], [e('Enter', 'Enter', 'c'), 'Ctrl+Enter'], [e(' ', 'Space', 'c'), 'Ctrl+Space'],
    // Caps Lock and Shift make no difference for a single letter.
    [e('g', 'KeyG'), 'G'], [e('G', 'KeyG'), 'G'], [e('G', 'KeyG', 's'), 'G'],
    // Azerty: the letter on the key, and digits without Shift.
    [e('a', 'KeyQ', 'c'), 'Ctrl+A'], [e('é', 'Digit2', 'c'), 'Ctrl+2'], [e('2', 'Digit2', 's'), '2'], [e('?', 'KeyM', 's'), '?'], [e('ù', 'Quote'), 'Ù'],
    [e('!', 'Digit1', 's'), '!'], [e('?', 'Digit7', 's'), '?'], [e('+', 'Equal', 'cs'), 'Ctrl++'], [e('1', 'Numpad1', 'c'), 'Ctrl+1'],
    // AltGr types a character.
    [e('@', 'Digit2', 'g'), '@'], [e('@', 'Digit2', 'cag'), '@'], [e('€', 'KeyE', 'cag'), '€'],
    // Russian, Arabic and Hindi keyboards.
    [e('о', 'KeyJ'), 'J'], [e('е', 'KeyT', 'c'), 'Ctrl+T'], [e('لا', 'KeyB'), 'B'], [e('्', 'KeyD'), 'D'], [e("'", 'KeyQ'), "'"],
    [e('Control', 'ControlLeft', 'c'), ''], [e('Dead', 'BracketLeft'), ''], [e('Process', 'KeyA'), ''], [{ ...e('a', 'KeyA'), isComposing: true }, ''],
  ]) assert.equal(keysOf(event, false), keys, JSON.stringify(event));
  assert.equal(keysOf(e('∂', 'KeyD', 'a'), true), 'Alt+D');
  assert.equal(keysOf(e('Dead', 'KeyE', 'a'), true), 'Alt+E');
  // From a page of an extension comes a plain object.
  assert.equal(keysOf({ key: 't', code: 'KeyT', ctrlKey: true }, false), 'Ctrl+T');
});
test('the usual keys are good and do not clash', () => {
  for (const env of [pc, mac, { ...pc, rtl: true }, { ...mac, rtl: true }]) {
    const all = chosen({}, env);
    for (const a of ACTIONS) {
      assert.deepEqual(all[a.id], usual(a, env), a.id);
      for (const k of all[a.id]) assert.equal(refused(a.id, k, env), '', `${a.id} ${k}`);
    }
  }
  assert.deepEqual(chosen({}, { ...pc, rtl: true }).back, ['Alt+ArrowRight']);
  assert.equal(new Set(ACTIONS.map((a) => a.id)).size, ACTIONS.length);
});
test('which keys cannot be used', () => {
  for (const [id, keys, why] of [
    ['bold', 'Ctrl+C', 'system'], ['bold', 'Ctrl+Shift+V', 'system'], ['bold', 'Ctrl+A', 'system'], ['bold', 'Ctrl+ArrowLeft', 'system'], ['bold', 'Ctrl+Space', 'system'], ['bold', 'Alt+F4', 'system'],
    ['bold', 'Ctrl+1', 'fixed'], ['bold', 'Alt+2', 'fixed'], ['bold', 'F1', 'fixed'], ['bold', 'Ctrl++', 'fixed'], ['bold', 'Ctrl+-', 'fixed'],
    ['bold', 'G', 'modifier'], ['bold', 'Enter', 'modifier'], ['approveany', 'G', 'modifier'], ['bold', 'Ctrl+Alt+B', 'types'],
    ['bold', 'Ctrl+M', ''], ['bold', 'Alt+B', ''], ['bold', 'F8', ''], ['bold', 'Ctrl+.', ''],
    ['approve', 'Ctrl+G', 'single'], ['approve', 'Enter', 'system'], ['approve', 'ArrowDown', 'system'], ['approve', 'Space', 'system'], ['approve', '?', 'fixed'], ['approve', 'Escape', 'system'],
    ['approve', 'Y', ''], ['approve', ';', ''], ['approve', 'F8', ''], ['reject', 'Delete', ''], ['nothing', 'Y', 'unknown'], ['bold', '', 'unknown'],
  ]) assert.equal(refused(id, keys, pc), why, `${id} ${keys}`);
  assert.equal(refused('bold', 'Alt+B', mac), 'types');
  assert.equal(refused('bold', 'Ctrl+M', mac), 'system');
});
test('your own keys', () => {
  const own = withKeys({}, 'next', ['N'], pc);
  assert.deepEqual(own, { next: ['N'] });
  assert.deepEqual(chosen(own, pc).next, ['N']);
  assert.deepEqual(withKeys(own, 'next', ['J'], pc), {});
  assert.deepEqual(chosen({ next: [] }, pc).next, []);
  assert.equal(owner({}, 'bold', 'Ctrl+I', pc).id, 'italic');
  assert.equal(owner({ italic: [] }, 'bold', 'Ctrl+I', pc), undefined);
  assert.equal(owner({}, 'calculate', 'F5', pc), undefined);
  assert.equal(owner({}, 'next', 'N', pc), undefined);
});
test('a wrong or old file does no harm', () => {
  assert.deepEqual(chosen({ bold: 'Ctrl+M', next: ['ArrowDown', 7, 'N', 'N'], other: ['X'] }, pc).bold, ['Ctrl+B']);
  assert.deepEqual(chosen({ next: ['ArrowDown', 7, 'N', 'N'] }, pc).next, ['N']);
  for (const x of [null, undefined, 'x', []]) assert.deepEqual(chosen(x, pc).approve, ['G']);
  // What publishes gives way, so moving to the next page never turns into approving.
  const all = chosen({ approve: ['J'], next: ['J'], preview: ['T'] }, pc);
  assert.deepEqual([all.next, all.approve, all.preview, all.revert], [['J'], [], ['T'], []]);
  assert.deepEqual(chosen({ approve: ['J'] }, pc).approve, []);
});
test('the screens keep their letters', () => {
  const all = chosen({ approve: ['Y'], reject: ['Delete'], preview: [] }, pc);
  const press = (...x) => usualLetter(all, e(...x), false);
  assert.equal(press('y', 'KeyY'), 'g');
  assert.equal(press('g', 'KeyG'), '');
  assert.equal(press('Delete', 'Delete'), 'a');
  assert.equal(press('v', 'KeyV'), '');
  assert.equal(press('ArrowDown', 'ArrowDown'), 'arrowdown');
});
test('what the browser may not do', () => {
  for (const x of [e('F5', 'F5', 'c'), e('R', 'KeyR', 'cs'), e('w', 'KeyW', 'c'), e('ArrowLeft', 'ArrowLeft', 'a')]) assert.ok(quiet(x, false));
  for (const x of [e('c', 'KeyC', 'c'), e('f', 'KeyF', 'c'), e('g', 'KeyG'), e('z', 'KeyZ', 'c')]) assert.ok(!quiet(x, false));
  // On a Mac this goes a word to the left.
  assert.ok(!quiet(e('ArrowLeft', 'ArrowLeft', 'a'), true));
});
test('as it is shown', () => {
  assert.equal(shownKeys('Ctrl+Shift+K', false), 'Ctrl+Shift+K');
  assert.equal(shownKeys('Ctrl+Shift+K', true), 'Cmd+Shift+K');
  assert.equal(shownKeys('Alt+ArrowLeft', false), 'Alt+←');
  assert.equal(shownKeys('Ctrl++', true), 'Cmd++');
  assert.ok(isSingle('G') && isSingle('?') && !isSingle('F5'));
});
