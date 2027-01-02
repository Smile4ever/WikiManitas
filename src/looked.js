// The page on the web of something the AI looked at while it answered.
const BEFORE = {
  user_info: 'User:',
  user_contributions: 'Special:Contributions/',
  page_links: 'Special:WhatLinksHere/',
};
export function addressOf({ kind, what, wiki }) {
  if (kind === 'archive' || kind === 'read_web_page') return what;
  if (kind === 'read_manual') return `https://github.com/Smile4ever/WikiManitas/blob/main/docs/manual/${what}.md`;
  if (kind === 'wikidata_item' && /^Q\d+$/i.test(what)) return `https://www.wikidata.org/wiki/${what}`;
  const page = (t) => `https://${wiki}/wiki/${encodeURIComponent(t.replaceAll(' ', '_'))}`;
  const script = (q) => `https://${wiki}/w/index.php?${new URLSearchParams(q)}`;
  if (kind === 'compare_revisions') return script({ diff: what });
  if (kind === 'page_history') return script({ title: what, action: 'history' });
  if (kind === 'search_pages') return script({ search: what });
  return page((BEFORE[kind] ?? '') + what);
}
