const NAMES = { Comma: ',', Period: '.', Up: 'ArrowUp', Down: 'ArrowDown', Left: 'ArrowLeft', Right: 'ArrowRight' };
/** Is this the key of a shortcut as extensions write it, such as Ctrl+Alt+D or Shift+F2? */
export function pressed(shortcut, e, mac = false) {
  const parts = String(shortcut)
      .split('+')
      .map((p) => p.trim()),
    key = parts.pop();
  const has = (...names) => parts.some((p) => names.includes(p));
  // On a Mac, Ctrl means the command key.
  const ctrl = mac ? has('MacCtrl') : has('Ctrl', 'Command'),
    meta = mac && has('Ctrl', 'Command');
  if (!!e.ctrlKey !== ctrl || !!e.metaKey !== meta || !!e.altKey !== has('Alt') || !!e.shiftKey !== has('Shift'))
    return false;
  // The place of the key, because Alt or Shift can make another sign of it.
  if (/^[A-Z]$/.test(key)) return e.code === `Key${key}`;
  if (/^\d$/.test(key)) return e.code === `Digit${key}` || e.code === `Numpad${key}`;
  return e.key === (NAMES[key] ?? key) || e.code === key;
}
