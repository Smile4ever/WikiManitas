// What MediaWiki tells the scripts of a page about it.
import { invoke } from '@tauri-apps/api/core';
import { wikiOrigin } from './preview.js';
import { WIKIS } from './webext-where.js';

/** What MediaWiki tells the scripts of a page about it, in `mw.config`, and the address of its loader. Asked only for extensions that use `mw`. */
const facts = new Map();
export async function mediawiki(x, title, wiki) {
  const origin = wikiOrigin(wiki),
    key = `${origin} ${title}`;
  if (!WIKIS.test(new URL(origin).hostname)) return null;
  if (facts.has(key)) return facts.get(key);
  const lang = document.documentElement.lang || 'en';
  const url = `${origin}/w/api.php?${new URLSearchParams({ action: 'query', format: 'json', formatversion: '2', titles: title, prop: 'info|pageprops', ppprop: 'wikibase_item', meta: 'siteinfo', siprop: 'general|namespaces' })}`;
  const r = await invoke('extension_fetch', { method: 'GET', url, headers: [], body: '', jar: null });
  const {
    pages: [p] = [{}],
    general = {},
    namespaces = {},
  } = JSON.parse(new TextDecoder().decode(Uint8Array.from(atob(r.body), (c) => c.charCodeAt(0)))).query ?? {};
  const ns = p.ns ?? 0,
    name = title.replace(/ /g, '_'),
    host = new URL(origin).hostname,
    all = Object.values(namespaces);
  const config = {
    wgPageName: name,
    wgTitle: ns ? title.slice(title.indexOf(':') + 1) : title,
    wgRelevantPageName: name,
    wgArticleId: p.pageid ?? 0,
    wgRelevantArticleId: p.pageid ?? 0,
    wgRevisionId: p.lastrevid ?? 0,
    wgCurRevisionId: p.lastrevid ?? 0,
    wgNamespaceNumber: ns,
    wgCanonicalNamespace: namespaces[ns]?.canonical?.replace(/ /g, '_') ?? '',
    wgCanonicalSpecialPageName: false,
    wgIsMainPage: title === general.mainpage,
    wgIsArticle: true,
    wgIsRedirect: !!p.redirect,
    wgAction: 'view',
    wgPageContentModel: p.contentmodel ?? 'wikitext',
    wgContentLanguage: general.lang ?? 'en',
    wgPageContentLanguage: p.pagelanguage ?? general.lang ?? 'en',
    wgUserLanguage: lang,
    wgUserName: null,
    wgUserId: null,
    wgUserGroups: ['*'],
    wgCategories: [],
    wgRestrictionEdit: [],
    wgServer: `//${host}`,
    wgServerName: host,
    wgScript: '/w/index.php',
    wgScriptPath: '/w',
    wgArticlePath: '/wiki/$1',
    wgDBname: general.wikiid ?? '',
    wgSiteName: general.sitename ?? '',
    wgVersion: String(general.generator ?? '').replace(/^MediaWiki /, ''),
    wgWikibaseItemId: p.pageprops?.wikibase_item ?? null,
    wgFormattedNamespaces: Object.fromEntries(all.map((n) => [n.id, n.name])),
    wgNamespaceIds: Object.fromEntries(
      all.flatMap((n) =>
        [n.name, n.canonical].filter((s) => s !== undefined).map((s) => [s.toLowerCase().replace(/ /g, '_'), n.id]),
      ),
    ),
    skin: 'vector',
    debug: false,
  };
  const found = {
    slot: x.page.slot,
    config,
    loader: `${origin}/w/load.php?${new URLSearchParams({ lang, modules: 'startup', only: 'scripts', raw: '1', skin: 'vector' })}`,
  };
  if (facts.size > 50) facts.clear();
  facts.set(key, found);
  return found;
}
