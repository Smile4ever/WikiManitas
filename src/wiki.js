import { shared } from './shared.svelte.js';
/** The server of a tab's wiki; empty means the default wiki. */
export const hostOf = (wiki) =>
  wiki || (URL.canParse(shared.inst?.api_url ?? '') ? new URL(shared.inst.api_url).hostname : 'en.wikipedia.org');
/** What the AI said about a change on the watchlist is kept under this name. A tab can show the changes of other wikis too, and those can have the same numbers. */
export const verdictKey = (own, { wiki, rev }) => (wiki === own ? `${rev}` : `${wiki} ${rev}`);
/** The wikis of Wikimedia, which all know the registration of WikiManitas. */
export const isWikimedia = (host) =>
  /(^|\.)(wikipedia|wikimedia|wikidata|wiktionary|wikibooks|wikinews|wikiquote|wikisource|wikiversity|wikivoyage|wikifunctions|mediawiki)\.org$/.test(
    host,
  );
/** Content language of a wiki, such as "de". A test server counts as the Dutch Wikipedia, as in the backend. */
export function languageOf(wiki) {
  const host = hostOf(wiki);
  if (!host.endsWith('.org')) return 'nl';
  const known = shared.inst?.wikis?.find((w) => w.host === host)?.language;
  const code = host.split('.')[0];
  return (
    known ||
    (/^(test2?|simple|commons|meta|species|incubator|outreach|foundation|wikimania|www)$/.test(code) ? 'en' : code)
  );
}
/** Whether a page has a category, or gets one from a template, as far as the text shows. The core checks this in article.rs. */
export function hasCategory(text, wiki) {
  const host = hostOf(wiki);
  // On the Italian Wikipedia templates such as {{Bio}} add most categories, elsewhere those of a disambiguation page do.
  if (languageOf(wiki) === 'it' || /\{\{\s*(dp|disambig|hndis|begriffsklärung|homonymie|desambigua)/i.test(text))
    return true;
  const names = [
    'category',
    'categorie',
    ...(shared.inst?.wikis?.find((w) => w.host === host)?.cat ?? []).map((c) => c.toLowerCase()),
  ];
  return [...text.matchAll(/\[\[\s*([^[\]|:]+?)\s*:/g)].some((m) => names.includes(m[1].toLowerCase()));
}
