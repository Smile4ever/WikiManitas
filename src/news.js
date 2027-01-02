// What changed in each version, from CHANGELOG.md. The build puts the newest versions in the app: see news-plugin.js.
const REPO = 'https://github.com/Smile4ever/WikiManitas/blob/main/';
export const CHANGELOG = `${REPO}CHANGELOG.md`;
const HEADING = /^## +v?(\d+\.\d+\.\d+)(?: +\(([^)]*)\))? *$/;

/** The versions in the changelog, newest first: { version, date, text }. The date is empty while a version is not released yet. */
export function versions(text) {
  const out = [];
  for (const line of text.split(/\r?\n/)) {
    const m = HEADING.exec(line);
    if (m) out.push({ version: m[1], date: /^\d{4}-\d\d-\d\d$/.test(m[2] ?? '') ? m[2] : '', lines: [] });
    // Another heading of this size, or what is above the first version, belongs to no version.
    else if (/^## /.test(line)) out.push({ lines: [] });
    else out.at(-1)?.lines.push(line);
  }
  return out
    .filter((v) => v.version)
    .map(({ version, date, lines }) => ({ version, date, text: linked(lines.join('\n').trim()) }));
}
/** Links to files of the project, such as docs/manual/log.md#x, open on GitHub: the app has no copy of the manual to show. */
export const linked = (text) =>
  text.replace(/\]\((?![a-z][a-z\d+.-]*:|#|\/)(?:\.\/)?([^\s()]+)\)/gi, (_, path) => `](${REPO}${path})`);

/** Is version `a` newer than `b`? Never when one of them is not a plain version number. */
export function newer(a, b) {
  const [x, y] = [a, b].map((v) => (/^\d+\.\d+\.\d+$/.test(v ?? '') ? v.split('.').map(Number) : null));
  if (!x || !y) return false;
  const n = x.findIndex((v, i) => v !== y[i]);
  return n >= 0 && x[n] > y[n];
}
/** The versions you did not have yet when you used `before`. Without it, only the newest. */
export const unseen = (list, before) =>
  (before ? list.filter((v) => newer(v.version, before)) : list.slice(0, 1)).map((v) => v.version);
