// The filters of "Fighting vandalism", as the core reads them (vandalfilter.rs). Empty is off.
/** Each tag is a question of its own to the wiki. */
export const MOST_TAGS = 5;
const number = (n) =>
  n !== '' && Number(n) >= 1 && Number.isFinite(Number(n)) ? Math.min(Math.floor(Number(n)), 1e6) : null;
/** Takes only what is usable from what was typed or kept. */
export function clean(f) {
  const text = (x) => (typeof x === 'string' ? x.trim() : '');
  return {
    days: number(f?.days ?? ''),
    edits: number(f?.edits ?? ''),
    removed: number(f?.removed ?? ''),
    added: number(f?.added ?? ''),
    tags: [...new Set(Array.isArray(f?.tags) ? f.tags.map(text).filter(Boolean) : [])].slice(0, MOST_TAGS),
    category: text(f?.category),
    deep: f?.deep !== false,
  };
}
/** Which filters are on: "new", "tags", "size" and "category". */
export function inUse(f) {
  const c = clean(f);
  return [
    (c.days || c.edits) && 'new',
    c.tags.length && 'tags',
    (c.removed || c.added) && 'size',
    c.category && 'category',
  ].filter(Boolean);
}
/** The filters of last time, per wiki: tags and categories differ. */
const place = (host) => `vandalism-filters ${host}`;
export function kept(host) {
  try {
    return clean(JSON.parse(localStorage.getItem(place(host))));
  } catch {
    return clean();
  }
}
export function keep(host, f) {
  if (inUse(f).length) localStorage.setItem(place(host), JSON.stringify(clean(f)));
  else localStorage.removeItem(place(host));
}
