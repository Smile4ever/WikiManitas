const star = (s) =>
  s
    .split('*')
    .map((x) => x.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))
    .join('.*');
/** Does a whole address fit a glob of `include_globs`, where * is anything and ? is one character? */
export const globs = (glob, url) => new RegExp(`^${glob.split('?').map(star).join('.')}$`, 's').test(url);
/** Does an address fit a pattern such as *://*.wikipedia.org/wiki/*? */
export function fits(pattern, url) {
  const u = new URL(url),
    web = /^https?:$/.test(u.protocol);
  if (pattern === '<all_urls>') return web;
  const m = /^(\*|https?):\/\/(\*|(?:\*\.)?[^/*]+)(\/.*)$/.exec(pattern);
  if (!m || !web || (m[1] !== '*' && `${m[1]}:` !== u.protocol)) return false;
  const host = m[2].replace(/^\*\./, '');
  if (m[2] !== '*' && u.hostname !== host && !(m[2] !== host && u.hostname.endsWith(`.${host}`))) return false;
  return new RegExp(`^${star(m[3])}$`, 's').test(u.pathname + u.search);
}
/** Does the site of an address fit? A permission counts for a whole site, whatever comes after the host in the pattern. */
export const fitsSite = (pattern, url) => fits(pattern.replace(/^([^/]*\/\/[^/]+)\/.*$/, '$1/*'), url);
