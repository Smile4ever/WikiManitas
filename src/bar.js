// What is in the bar at the top, and in which order. An item is a name, such as 'settings', 'part:log', 'ext:<extension>' or
// 'space:1' for the room between buttons. Of the last kind there can be several.
export const START = [
  'back',
  'forward',
  'tabs',
  'goto',
  'space:1',
  'aihelp',
  'shortcuts',
  'settings',
  'message',
  'account',
  'mode',
];
export const isSpace = (id) => id.startsWith('space:');
const isExtension = (id) => id.startsWith('ext:');

/** The items of the bar. `kept` is what you made of it, empty for how it was; `off` is what you took out.
 *  What is in neither is new, such as the button of an extension you just installed: it gets its usual place.
 *  `fixed` always stays. */
export function layout(kept, off, extensions, fixed) {
  const list = kept.length ? [...new Set(kept)] : [...START];
  const missing = (id) => !list.includes(id) && (fixed.includes(id) || !off.includes(id));
  START.forEach((id, n) => {
    if (isSpace(id) || !missing(id)) return;
    const before = START.slice(0, n).findLast((x) => list.includes(x));
    list.splice(before ? list.indexOf(before) + 1 : 0, 0, id);
  });
  for (const id of extensions.filter(missing)) {
    const n = list.findLastIndex(isExtension),
      room = list.findLastIndex(isSpace);
    list.splice((n >= 0 ? n : room >= 0 ? room : list.length - 1) + 1, 0, id);
  }
  return list;
}
/** Puts an item in front of another one, or at the end. 'space' is a new one. */
export function put(list, id, before) {
  if (id === before) return list;
  if (id === 'space') {
    let n = 1;
    while (list.includes(`space:${n}`)) n++;
    id = `space:${n}`;
  }
  const rest = list.filter((x) => x !== id),
    n = rest.indexOf(before);
  return rest.toSpliced(n < 0 ? rest.length : n, 0, id);
}
/** What you took out: only what would otherwise come back by itself. An extension that is switched off now is remembered too. */
export const takenOut = (list, off, extensions) =>
  [...new Set([...START, ...extensions, ...off.filter(isExtension)])].filter(
    (id) => !isSpace(id) && !list.includes(id),
  );
