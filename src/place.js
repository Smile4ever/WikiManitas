/** Where the piece from `from` to `until` of the text `was` stands in the text `is`: [from, until], or null if it changed itself. */
export function placeNow(was, is, from, until) {
  if (was === is) return [from, until];
  let head = 0;
  while (head < was.length && head < is.length && was[head] === is[head]) head++;
  let tail = 0;
  while (tail < was.length - head && tail < is.length - head && was.at(-1 - tail) === is.at(-1 - tail)) tail++;
  if (until <= head) return [from, until];
  const shift = is.length - was.length;
  return from >= was.length - tail ? [from + shift, until + shift] : null;
}
