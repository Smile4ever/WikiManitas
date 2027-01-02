// Which extensions for pages there are, what each may do, and where its scripts belong.
import { convertFileSrc } from '@tauri-apps/api/core';
import { installed } from './extensions.svelte.js';
import { FIRST } from './window.js';
import { fits, globs } from './pattern.js';
import { wikiOrigin } from './preview.js';

/** Windows has no schemes of its own in its webview: there it is http://wmext.<host>/. */
export const address = (host, path = '') =>
  (convertFileSrc('', 'wmext').startsWith('http') ? `http://wmext.${host}.localhost/` : `wmext://${host}.localhost/`) +
  path;
export const SHELL = address('page');
export const pageAddress = (x, path) => address(`x${x.page.slot}`, path);
/** The extensions for pages that are switched on. Only in the first window. */
export const onPages = () => installed.list.filter((x) => FIRST && x.on && !x.problem && x.page);
/** Does this extension work here? The places are in src-tauri/src/extensions/store.rs; only 'screens' is a choice. */
export const worksIn = (x, place) => x.places.includes(place);
/** The wikis of Wikimedia. An extension can only read from them: see `request`. */
export const WIKIS =
  /(^|\.)(wikipedia|wikimedia|wikidata|wiktionary|wikibooks|wikinews|wikiquote|wikisource|wikiversity|wikivoyage|wikifunctions|mediawiki)\.org$/;
/** Does it use no other websites than those? Then the text of a page stays here. */
export const onlyWikis = (x) =>
  x.page.net.every((p) => p !== '<all_urls>' && WIKIS.test(p.split('/')[2].replace(/^\*\./, '')));
/** Would it make a difference for this extension to work on other screens? A list of tabs, for example, is only a panel. */
export const forScreens = (x) =>
  x.page.content.length > 0 || ['contextMenus', 'scripting', 'userScripts'].some((p) => has(x, p));
/** Those with parts of their own, next to the scripts on a page. A user script is only that. */
export const withBackground = () => onPages().filter((x) => !x.page.userscript);
const chosen = (c, url) =>
  c.matches.some((p) => fits(p, url)) &&
  !c.exclude.some((p) => fits(p, url)) &&
  (!c.globs.length || c.globs.some((g) => globs(g, url))) &&
  !c.exclude_globs.some((g) => globs(g, url));
/** Can it do something on this page later: in the menu, or by putting a script in it? Manifest V2 has no permission for the last one. */
const visits = (x, url) =>
  !x.page.userscript &&
  (has(x, 'contextMenus') ||
    ((x.page.generation === 2 || has(x, 'scripting') || has(x, 'userScripts')) &&
      (has(x, 'activeTab') || x.page.hosts.some((p) => fits(p, url)))));
/** The scripts for a page: [{ x, scripts, css }]. Without a script, the extension only may come later. */
export const scriptsFor = (url, place = 'previews') =>
  onPages()
    .filter((x) => worksIn(x, place))
    .flatMap((x) => {
      // Each file by itself, as in a browser: a mistake in one does not stop the next, and a script can see which file it is in. An empty name only makes the world of the extension.
      // The files of a user script belong together.
      const own = (c, n) =>
        x.page.userscript
          ? [`x${x.page.slot}-${n}.js`]
          : (c.js.length ? c.js : ['']).map((f) => `x${x.page.slot}/${f.split('/').map(encodeURIComponent).join('/')}`);
      const all = x.page.content.flatMap((c, n) => (chosen(c, url) ? [{ x, scripts: own(c, n), css: c.css }] : []));
      return all.length || !visits(x, url) ? all : [{ x, scripts: [], css: [] }];
    });
export const pageUrl = (title, wiki) =>
  `${wikiOrigin(wiki)}/wiki/${encodeURIComponent(title.replace(/ /g, '_')).replace(/%(3A|2F)/g, decodeURIComponent)}`;
/** What extensions get as the address of a screen of the app that is not a page: an empty page of its wiki. */
export const SCREEN = 'Special:BlankPage/WikiManitas';
/** The scripts for the screens of the app. What only has items for the menu needs no frame for that. */
export const screenScripts = (url) =>
  scriptsFor(url, 'screens').filter((s) => s.scripts.length || has(s.x, 'scripting') || has(s.x, 'userScripts'));
/** The address of a change on the wiki. */
export const diffUrl = (title, rev, base, wiki) =>
  `${wikiOrigin(wiki)}/w/index.php?title=${encodeURIComponent(title.replace(/ /g, '_'))}&diff=${rev}&oldid=${base || 'prev'}`;
/** The page of a change as user scripts look for it: the same buttons as on the wiki. `data-act` says what the app does for it. */
export const diffPage = (title, url, can) => {
  const h = document.createElement('h1');
  h.id = 'firstHeading';
  h.textContent = title;
  return (
    `${h.outerHTML}${can.patrol ? '<div class="patrollink">[<a data-act="patrol" href="#">patrol</a>]</div>' : ''}${can.next ? `<a id="differences-nextlink" data-act="next" href="${url.replace(/&/g, '&amp;').replace(/diff=.*/, 'diff=next')}">next</a>` : ''}` +
    // On the wiki, the second one appears after the first and is the confirmation.
    (can.thank
      ? '<a class="mw-thanks-thank-link" href="#">thank</a> <a class="mw-thanks-thank-link" data-act="thank" href="#">yes</a>'
      : '')
  );
};
/** Another list of scripts or another address needs a new frame. */
export const frameKey = (list, url) =>
  list.length
    ? `${url} ${list.map((s) => `${s.scripts.join() || s.x.id}${s.x.version}`).join()} ${installed.round}`
    : '';
export const fileOf = (s) => String(s).replace(/^\.?\//, '');
export const needs = (x, p) => {
  if (!has(x, p)) throw new Error(`This needs the permission "${p}"`);
};
export const has = (x, p) => x.permissions.includes(p);
