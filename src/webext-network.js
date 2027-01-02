// What extensions may do on the internet: requests and cookies.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { WIKIS, has, needs, onPages } from './webext-where.js';
import { fitsSite } from './pattern.js';
import { wikiOrigin } from './preview.js';
import { tell } from './webext-frames.js';

/** May this extension have cookies of this site? Never those of a wiki: with them it could publish in your name. */
export const jarFor = (x, u) =>
  has(x, 'cookies') &&
  x.page.net.some((p) => fitsSite(p, u.href)) &&
  !WIKIS.test(u.hostname) &&
  u.origin !== wikiOrigin('');
/** The sites that each extension uses with a login: id -> names. They open in the window of the app, so that the login gets here. */
const sites = new Map();
function uses(x, u) {
  if (!sites.has(x.id)) sites.set(x.id, new Set());
  sites.get(x.id).add(u.hostname.replace(/^www\./, ''));
}
export const isSite = (x, u) =>
  [...(sites.get(x.id) ?? [])].some(
    (h) => u.hostname === h || u.hostname.endsWith(`.${h}`) || h.endsWith(`.${u.hostname.replace(/^www\./, '')}`),
  );
const cookieSeen = ({ name, value, domain, hostOnly, path, secure, httpOnly, expires }) => ({
  name,
  value,
  domain: hostOnly ? domain : `.${domain}`,
  hostOnly,
  path,
  secure,
  httpOnly,
  session: !expires,
  ...(expires && { expirationDate: expires }),
  sameSite: 'no_restriction',
  storeId: 'firefox-default',
  firstPartyDomain: '',
  partitionKey: null,
});
/** The address for a function about cookies. */
function cookieUrl(x, url) {
  needs(x, 'cookies');
  const u = new URL(url);
  if (!jarFor(x, u)) throw new Error(`This extension may not use the cookies of ${u.host}`);
  uses(x, u);
  return u.href;
}
/** Sends a request to an address that this extension may use, also after every redirect. */
async function request(x, { url, method = 'GET', headers = [], body = '', redirect = 'follow', cookies = false }) {
  if (body.length > 14e6) throw new Error('This is too much to send');
  for (let n = 0; n < 10; n++) {
    const u = new URL(url);
    if (!x.page.net.some((p) => fitsSite(p, u.href))) throw new Error(`This extension may not use ${u.host}`);
    // Without your account an edit would still be public, under your address. You approve what is published.
    if (!/^(GET|HEAD)$/.test(method) && (WIKIS.test(u.hostname) || u.origin === wikiOrigin('')))
      throw new Error('Extensions can only read from a wiki');
    const jar = cookies && jarFor(x, u) ? x.id : null;
    if (jar) uses(x, u);
    const r = await invoke('extension_fetch', { method, url: u.href, headers, body, jar });
    const to = [301, 302, 303, 307, 308].includes(r.status) && r.headers.find(([k]) => k === 'location')?.[1];
    if (!to || redirect === 'manual') return { ...r, url: u.href };
    if (redirect === 'error') throw new Error('The address leads elsewhere');
    const next = new URL(to, u);
    if (next.origin !== u.origin) headers = headers.filter(([k]) => !/^(authorization|cookie)$/i.test(k));
    if (r.status === 303 ? method !== 'HEAD' : r.status < 303 && method === 'POST') {
      method = 'GET';
      body = '';
      headers = headers.filter(([k]) => !/^content-/i.test(k));
    }
    url = next.href;
  }
  throw new Error('Too many redirects');
}
listen('extension-cookies', ({ payload: { id, changes } }) => {
  const x = onPages().find((y) => y.id === id);
  if (x && has(x, 'cookies'))
    for (const { cookie, removed } of changes)
      if (jarFor(x, new URL(`https://${cookie.domain}/`)))
        tell(x, 'cookies.onChanged', [
          { cookie: cookieSeen(cookie), removed, cause: removed ? 'expired' : 'explicit' },
        ]);
}).catch((e) => console.error(e));
/**
 * What extensions can call: see webext-api.js.
 * @type {import('./webext-api.js').Calls}
 */
export const networkApi = {
  'net.fetch': (x, [how]) => request(x, how),
  'cookies.get': async (x, [{ url, name } = {}]) => {
    const c = (await invoke('extension_cookies', { id: x.id, url: cookieUrl(x, url) }))
      .filter((y) => y.name === name)
      .sort((a, b) => b.path.length - a.path.length)[0];
    return c ? cookieSeen(c) : null;
  },
  'cookies.getAll': async (x, [{ url, name, domain, path, secure, session } = {}]) => {
    needs(x, 'cookies');
    const all = await invoke('extension_cookies', { id: x.id, url: url ? cookieUrl(x, url) : null }),
      d = domain?.replace(/^\./, ''),
      same = (a, b) => a === undefined || a === b;
    return all
      .filter(
        (c) =>
          jarFor(x, new URL(`https://${c.domain}/`)) &&
          same(name, c.name) &&
          same(path, c.path) &&
          same(secure, c.secure) &&
          same(session, !c.expires) &&
          (!d || c.domain === d || c.domain.endsWith(`.${d}`)),
      )
      .map(cookieSeen);
  },
  'cookies.set': async (x, [{ url, name = '', value = '', expirationDate } = {}]) => {
    const c = await invoke('extension_cookie_set', {
      id: x.id,
      url: cookieUrl(x, url),
      name,
      value: String(value),
      expires: expirationDate ? Math.round(expirationDate) : null,
    });
    return c && cookieSeen(c);
  },
  'cookies.remove': async (x, [{ url, name = '' } = {}]) => {
    await invoke('extension_cookie_set', { id: x.id, url: cookieUrl(x, url), name, value: null, expires: null });
    return { url, name, storeId: 'firefox-default' };
  },
};
