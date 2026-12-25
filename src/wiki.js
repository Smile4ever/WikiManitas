import { shared } from './shared.svelte.js';
/** The server of a tab's wiki; empty means the default wiki. */
export const hostOf = (wiki) => wiki || (URL.canParse(shared.inst?.api_url ?? '') ? new URL(shared.inst.api_url).hostname : 'en.wikipedia.org');
/** Content language of a wiki, such as "de". A test server counts as the Dutch Wikipedia, as in the backend. */
export function languageOf(wiki) {
  const host = hostOf(wiki);
  if (!host.endsWith('.org')) return 'nl';
  const known = shared.inst?.wikis?.find((w) => w.host === host)?.language;
  const code = host.split('.')[0];
  return known || (/^(test2?|simple|commons|meta|species|incubator|outreach|foundation|wikimania|www)$/.test(code) ? 'en' : code);
}
