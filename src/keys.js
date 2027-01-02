// The keyboard shortcuts that you can change: what they do, their usual keys, and which keys cannot be used.
// Plain code without the app around it, so that test/keys.test.js can run it. What stays fixed is in FIXED and in Shortcuts.svelte.

/** Marks a text for i18n-keys.mjs; the screen translates it. */
const _t = (s) => s;
/** The system, as far as it matters for keys. */
export const MAC = /mac/i.test(globalThis.navigator?.platform ?? '');

/**
 * `keys` are the usual ones, written as `keysOf` gives them. An action with a `letter` is one key that only works outside
 * text fields; the screens know it by that letter, whatever key you chose. `publishes`: others see what it does.
 */
export const ACTIONS = [
  { id: 'newtab', group: 'all', name: _t('New tab'), keys: ['Ctrl+T'] },
  { id: 'newwindow', group: 'all', name: _t('New window'), keys: ['Ctrl+N'] },
  { id: 'closetab', group: 'all', name: _t('Close tab'), keys: ['Ctrl+W'] },
  { id: 'reopen', group: 'all', name: _t('Reopen closed tab'), keys: ['Ctrl+Shift+T'] },
  { id: 'back', group: 'all', name: _t('Back'), keys: ['Alt+ArrowLeft'], mac: ['Ctrl+['], rtl: ['Alt+ArrowRight'] },
  {
    id: 'forward',
    group: 'all',
    name: _t('Forward'),
    keys: ['Alt+ArrowRight'],
    mac: ['Ctrl+]'],
    rtl: ['Alt+ArrowLeft'],
  },
  { id: 'search', group: 'all', name: _t('Search tabs, tasks, settings and pages'), keys: ['Ctrl+P', 'Ctrl+Shift+A'] },
  { id: 'save', group: 'all', name: _t('Save changes, without publishing'), keys: ['Ctrl+S'] },
  { id: 'refresh', group: 'all', name: _t('Refresh tab'), keys: ['F5', 'Ctrl+R'] },
  { id: 'calculate', group: 'work', name: _t('Calculate proposals'), keys: ['F5'] },
  { id: 'approveany', group: 'review', name: _t('Approve, also while typing'), keys: ['Ctrl+Enter'], publishes: true },
  { id: 'bold', group: 'text', name: _t('Bold'), keys: ['Ctrl+B'] },
  { id: 'italic', group: 'text', name: _t('Italic'), keys: ['Ctrl+I'] },
  { id: 'link', group: 'text', name: _t('Link to a page'), keys: ['Ctrl+K'] },
  { id: 'footnote', group: 'text', name: _t('Footnote'), keys: ['Ctrl+Shift+K'] },
  { id: 'find', group: 'text', name: _t('Find and replace'), keys: ['Ctrl+F'] },
  { id: 'approve', group: 'letters', name: _t('Approve'), letter: 'g', publishes: true },
  { id: 'reject', group: 'letters', name: _t('Reject'), letter: 'a' },
  { id: 'edit', group: 'letters', name: _t('Edit'), letter: 'b' },
  { id: 'preview', group: 'letters', name: _t('Preview'), letter: 'v' },
  { id: 'difference', group: 'letters', name: _t('Difference (single page)'), letter: 'd' },
  { id: 'history', group: 'letters', name: _t('History'), letter: 'h' },
  { id: 'next', group: 'letters', name: _t('Next'), letter: 'j' },
  { id: 'previous', group: 'letters', name: _t('Previous'), letter: 'k' },
  { id: 'revert', group: 'letters', name: _t('Revert (vandalism)'), letter: 't', publishes: true },
  { id: 'fine', group: 'letters', name: _t('All right (vandalism, assessing)'), letter: 'o' },
];
const byId = Object.fromEntries(ACTIONS.map((a) => [a.id, a]));

/** The usual keys of an action. In a language from right to left, back is to the right. */
export function usual(a, { mac = MAC, rtl = false } = {}) {
  if (a.letter) return [a.letter.toUpperCase()];
  return (mac && a.mac) || (rtl && a.rtl) || a.keys;
}

const NAMED = /^(F\d{1,2}|Enter|Arrow(Left|Right|Up|Down)|Page(Up|Down)|Home|End|Insert|Delete|Backspace|Tab|Escape)$/;
/**
 * The keys of an event, such as "Ctrl+Shift+K", "F5", "G" or "?"; empty for a key that cannot be a shortcut. Cmd counts as Ctrl.
 * A letter or sign is the one on the key, so on azerty Ctrl+A is the key that says A. Digits go by their place, because azerty needs
 * Shift for them. A keyboard without Latin letters, such as a Russian one, also goes by the place.
 */
export function keysOf(e, mac = MAC) {
  if (e.isComposing) return '';
  // With AltGr you type a character, also if the system says that this is Ctrl and Alt.
  const graph = !!e.getModifierState?.('AltGraph');
  const ctrl = !graph && !!(e.ctrlKey || e.metaKey),
    alt = !graph && !!e.altKey;
  const code = e.code ?? '',
    digit = /^(?:Digit|Numpad)(\d)$/.exec(code)?.[1],
    place = /^Key([A-Z])$/.exec(code)?.[1];
  let key = e.key ?? '',
    sign = false;
  if (key === ' ') key = 'Space';
  else if (!NAMED.test(key)) {
    const one = [...key].length === 1;
    if (digit !== undefined && (one || key === 'Dead') && !graph && (ctrl || alt || !e.shiftKey || key === digit))
      key = digit;
    // On a Mac, Alt makes another character of a letter.
    else if (
      place &&
      !graph &&
      ((mac && alt) || !/^([\p{Script=Latin}\p{P}\p{S}]|Dead|Process|Unidentified)$/u.test(key))
    )
      key = place;
    else if (!one) return '';
    else if (/\p{L}/u.test(key)) key = key.toUpperCase();
    else sign = true;
  }
  // Whether a sign needs Shift differs per keyboard. Without Ctrl or Alt, a capital is the same key too.
  const shift = e.shiftKey && !sign && (ctrl || alt || NAMED.test(key) || key === 'Space');
  return `${ctrl ? 'Ctrl+' : ''}${alt ? 'Alt+' : ''}${shift ? 'Shift+' : ''}${key}`;
}
/** "Ctrl+Shift+K" in two parts: the modifiers and the key, which can be + itself. */
function parts(keys) {
  const [, before, key] = /^((?:(?:Ctrl|Alt|Shift)\+)*)(.+)$/s.exec(keys) ?? ['', '', ''];
  return [before, key];
}
/** One character without Ctrl or Alt: the setting for single letters is about these. */
export const isSingle = (keys) => [...keys].length === 1;

/** Keys of the app that always stay the same. */
const FIXED = /^(F1|\?|Ctrl\+(Shift\+)?\d|Alt\+(Shift\+)?\d|Ctrl\+[+=_-])$/;
/** Keys for copying, undoing and moving through text, and for the system. */
const TAKEN = /^(Ctrl\+(Shift\+)?[CVXYZ]|Ctrl\+A|Alt\+F4|Shift\+F10|F1[0-2]|Ctrl\+(Shift\+)?Q)$/;
const TAKEN_MAC = /^Ctrl\+([HM,`]|Alt\+.*)$/;
const MOVES = /^(Arrow.*|Page(Up|Down)|Home|End|Insert|Delete|Backspace|Tab|Escape|Space)$/;

/**
 * Why this action cannot have these keys, without looking at the other actions: a word that Keys.svelte explains, or nothing.
 * @param {string} id
 * @param {string} keys
 * @param {{ mac?: boolean, rtl?: boolean }} [env]
 */
export function refused(id, keys, { mac = MAC } = {}) {
  const a = byId[id],
    [before, key] = parts(keys);
  if (!a || !key) return 'unknown';
  // What the app comes with is always good, on every system.
  if ([a.keys, a.mac, a.rtl].some((x) => x?.includes(keys))) return '';
  if (FIXED.test(keys)) return 'fixed';
  if (TAKEN.test(keys) || (mac && TAKEN_MAC.test(keys))) return 'system';
  if (a.letter) {
    if (/Ctrl|Alt/.test(before)) return 'single';
    return key === 'Enter' || (MOVES.test(key) && !/^(Insert|Delete)$/.test(keys)) ? 'system' : '';
  }
  if (/Ctrl\+Alt/.test(before) || (mac && /^(Shift\+)?Alt|^Alt/.test(before) && isSingle(key))) return 'types';
  if (MOVES.test(key)) return 'system';
  return /Ctrl|Alt/.test(before) || /^F\d/.test(key) ? '' : 'modifier';
}
/** May both have the same key? In a task, calculating goes before refreshing. */
const together = (a, b) => [a, b].sort().join() === 'calculate,refresh';

/**
 * The keys of every action, by its id. `own` is what the user chose: { id: [keys] }, where an empty list is off.
 * Should two want the same key, such as after an update or from a file, then your own choice wins, and what publishes comes last.
 */
export function chosen(own, env = {}) {
  const mine = own && typeof own === 'object' ? own : {},
    out = {},
    used = {};
  const rank = (a) => (a.publishes ? 2 : 0) + (Array.isArray(mine[a.id]) ? 0 : 1);
  for (const a of [...ACTIONS].sort((x, y) => rank(x) - rank(y))) {
    const wanted = Array.isArray(mine[a.id])
      ? mine[a.id].filter((k) => typeof k === 'string' && !refused(a.id, k, env))
      : usual(a, env);
    out[a.id] = wanted.filter((k, n) => wanted.indexOf(k) === n && !used[k]?.some((id) => !together(id, a.id)));
    for (const k of out[a.id]) (used[k] ??= []).push(a.id);
  }
  return out;
}
/** The action that already has these keys, if that is a problem. */
export function owner(own, id, keys, env) {
  const all = chosen(own, env);
  return ACTIONS.find((a) => a.id !== id && all[a.id].includes(keys) && !together(a.id, id));
}
/** What the user chose, with these keys for an action. What is usual again is not kept. */
export function withKeys(own, id, keys, env) {
  const { [id]: _, ...rest } = own ?? {},
    now = usual(byId[id], env);
  return keys.length === now.length && keys.every((k) => now.includes(k)) ? rest : { ...rest, [id]: keys };
}

/** What the browser would do itself with these keys, such as loading the window again. They stay quiet when no action has them. */
export function quiet(e, mac = MAC) {
  const keys = keysOf(e, mac);
  return (
    /(^|\+)F5$|^F1$|^Ctrl\+(Shift\+)?[RWTNPS]$/.test(keys) ||
    (mac ? /^Ctrl\+[[\]]$/ : /^Alt\+Arrow(Left|Right)$/).test(keys)
  );
}

/** The screens know an action by its usual letter: this gives that letter, or for other keys their name in lower case, such as "arrowup". */
export function usualLetter(all, e, mac = MAC) {
  const keys = keysOf(e, mac),
    a = keys && ACTIONS.find((x) => x.letter && all[x.id].includes(keys));
  return a ? a.letter : (e.key ?? '').length > 1 ? e.key.toLowerCase() : '';
}

const SHOWN = {
  ArrowLeft: '←',
  ArrowRight: '→',
  ArrowUp: '↑',
  ArrowDown: '↓',
  PageUp: 'Page Up',
  PageDown: 'Page Down',
  Escape: 'Esc',
};
/** As on the keyboard: on a Mac with Cmd. */
export function shownKeys(keys, mac = MAC) {
  const [before, key] = parts(keys);
  return (mac ? before.replace('Ctrl', 'Cmd') : before) + (SHOWN[key] ?? key);
}
