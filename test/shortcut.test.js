import test from 'node:test';
import assert from 'node:assert';
import { pressed } from '../src/shortcut.js';
test('shortcuts of extensions', () => {
  const e = (code, key, more = {}) => ({ code, key, ...more });
  assert.ok(pressed('Ctrl+Alt+D', e('KeyD', '∂', { ctrlKey: true, altKey: true })));
  assert.ok(!pressed('Ctrl+Alt+D', e('KeyD', 'd', { ctrlKey: true })));
  assert.ok(pressed('Shift+F2', e('F2', 'F2', { shiftKey: true })));
  assert.ok(!pressed('F2', e('F2', 'F2', { shiftKey: true })));
  assert.ok(pressed('Alt+Shift+1', e('Digit1', '!', { altKey: true, shiftKey: true })));
  assert.ok(pressed('Ctrl+Left', e('ArrowLeft', 'ArrowLeft', { ctrlKey: true })));
  assert.ok(pressed('Command+Shift+U', e('KeyU', 'U', { metaKey: true, shiftKey: true }), true));
  assert.ok(pressed('Ctrl+Space', e('Space', ' ', { ctrlKey: true })));
});
