// A bot password as the page Special:BotPasswords gives it. MediaWiki itself accepts no other form (BotPassword::canonicalizeLoginData).
const PASSWORD = /(?<![0-9A-Za-z_])[0-9a-w]{32,}(?![0-9A-Za-z_])/g;
const WHOLE = /^(.+@)?[0-9a-w]{32,}$/s;
/** Without the signs you don't see, and with ordinary spaces. */
const clean = (s) =>
  s
    .replace(/[\u200b-\u200f\u202a-\u202e\u2060-\u2069\ufeff]/g, '')
    .replace(/[\u00a0\u202f]/g, ' ')
    .replace(/\r\n?/g, '\n')
    .normalize('NFC');
const decode = (s) =>
  s
    .replace(/<[^>]*>/g, '')
    .replace(/&#(x?)([0-9a-f]+);/gi, (m, x, n) => {
      const c = parseInt(n, x ? 16 : 10);
      return c <= 0x10ffff ? String.fromCodePoint(c) : m;
    })
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&nbsp;/g, ' ')
    .replace(/&amp;/g, '&');
/** What stands behind a label such as "Username:" on the same line. */
const value = (s) =>
  s
    .split(/[:：\t|"“„«「]/)
    .at(-1)
    .trim();
const words = (s) => s.split(/\s+/).filter(Boolean);

/** The page has the name and the password in bold, in every language. */
function bold(html, password) {
  const all = [...html.matchAll(/<(strong|b)\b[^>]*>(.*?)<\/\1\s*>/gis)].map((m) => clean(decode(m[2])).trim());
  return all.includes(password) ? (all.find((s) => /.@./.test(s) && !s.endsWith(`@${password}`)) ?? '') : '';
}
/** The name in `before`, which ends with it. The page repeats the name without the app further on, and that says where it starts. */
function nameIn(before, text) {
  let loose = '';
  for (let n = Math.min(before.length, 255); n > 0; n--) {
    const s = before.slice(-n);
    if (/^\s|\n/.test(s) || text.indexOf(s) === text.lastIndexOf(s)) continue;
    if (n === before.length || !/[\p{L}\p{N}]/u.test(before.at(-n - 1))) return s;
    loose ||= s;
  }
  // One letter that is also elsewhere says nothing.
  if (loose.length > 2) return loose;
  const line = before.split('\n').at(-1),
    short = value(line);
  return short !== line.trim() || words(short).length < 4 ? short : words(short).at(-1);
}
/** The app in `after`, which begins with it, and which the page repeats in front of the password. */
function appIn(after, repeated) {
  for (let n = Math.min(after.length, 32); n > 0; n--)
    if (repeated.endsWith(after.slice(0, n))) return after.slice(0, n).trim();
  return (/^[\w.-]+/.exec(after) ?? /^[^\s,;]+/.exec(after))?.[0].replace(/\.+$/, '') ?? '';
}

/**
 * Takes the username and the password out of the text of the page that gives them, in any language, or out of a piece of it.
 * Also in the form for old programs: the normal name, and app@password. `login` is empty when only the password is in it.
 * null when there is no such password in it.
 */
export function read(text, html = '') {
  text = clean(text ?? '').trim();
  const found = [...text.matchAll(PASSWORD)],
    password = found[0]?.[0];
  if (!password || found.some((m) => m[0] !== password)) return null;
  const marked = bold(html ?? '', password);
  if (marked) return { login: marked, password };
  const old = text.indexOf(`@${password}`),
    at = [...text.matchAll(/@/g)].map((m) => m.index).find((i) => i && i !== old);
  const repeated = old < 0 ? '' : text.slice(0, old);
  if (at !== undefined) {
    const name = nameIn(text.slice(0, at), text),
      app = appIn(text.slice(at + 1), repeated);
    if (name && app) return { login: `${name}@${app}`, password };
  }
  if (old < 0) return { login: '', password };
  const app = value(repeated.split(/[\n\t]/).at(-1))
    .split(' ')
    .at(-1);
  const cells = repeated
      .split(/[\n\t]/)
      .slice(0, -1)
      .filter((x) => x.trim()),
    name = value(cells.at(-1) ?? '');
  return app && name && words(name).length < 5
    ? { login: `${name}@${app}`, password }
    : { login: '', password: app ? `${app}@${password}` : password };
}

/** What cannot be right, before anything is sent: 'name' without the part of the app, 'password' when it is not one of these. */
export function mistake(login, password) {
  const [l, p] = [login.trim(), password.trim()];
  if (!l.includes('@') && !(WHOLE.test(p) && p.includes('@'))) return 'name';
  return WHOLE.test(p) ? '' : 'password';
}
/** Is this the form of a bot password, so that it need not be typed again? */
export const isBotPassword = (p) => WHOLE.test(p.trim());
