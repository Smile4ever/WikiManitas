// Searching and replacing in the text field: text and numbers in, text and numbers out.
/** The pattern for what you look for. With `regex`, $1 in the replacement is what the first group found. Undefined if it is not valid. */
export function patternOf(find, regex, exact) {
  const [source, flags] = [regex ? find : find.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), exact ? 'gm' : 'gim'];
  // Strict first, for \p{L}; the other way also takes a superfluous \ such as in \-.
  for (const f of [`${flags}u`, flags])
    try {
      return new RegExp(source, f);
    } catch {
      /* next */
    }
  return undefined;
}
/** Every place found: [from, long]. `part` has { from, until } if only that part of the text counts. */
export const hitsIn = (text, pattern, part) =>
  [...text.matchAll(pattern)]
    .filter((m) => m[0] && (!part || (m.index >= part.from && m.index + m[0].length <= part.until)))
    .map((m) => [m.index, m[0].length]);
/** The replacement `door` for what was found. It is searched again at its own place, so that ^, $ and groups still fit. */
export function instead(text, [i, n], pattern, door) {
  const one = new RegExp(pattern.source, pattern.flags.replace('g', 'y'));
  one.lastIndex = i;
  const m = one.exec(text);
  return door.replace(
    /\$(?:(\$)|(\d)|<([^>]+)>|\{([^}]+)\})/g,
    (all, dollar, nr, name, name2) =>
      dollar ??
      (nr !== undefined ? (nr === '0' ? text.slice(i, i + n) : (m?.[nr] ?? '')) : (m?.groups?.[name ?? name2] ?? '')),
  );
}
