const LINKS = 'a{pointer-events:none}';
// For when the layout of the wiki cannot be fetched.
const SIMPLE = 'body{font:15px/1.6 sans-serif;color:#202122;background:#fff;margin:16px;overflow-wrap:anywhere}a{color:#36c;text-decoration:none}a.new{color:#d73333}table{border-collapse:collapse;font-size:14px}.wikitable td,.wikitable th{border:1px solid #a2a9b1;padding:4px 8px}.infobox,.tright,figure{float:right;clear:right;margin:0 0 12px 16px;max-width:300px}img{max-width:100%;height:auto}.reference{font-size:.75em}';
// The skin also lays out the page around the article; here there is only the article.
const WIKI = 'html,body{background:#fff!important;height:auto!important}body{margin:0!important;padding:14px 18px!important}#content{margin:0!important;padding:0!important;border:0!important}';
/** Makes the page HTML of a wiki ready for a closed-off iframe: the layout of the wiki if the core found it, links that do nothing, full image addresses. */
export function previewPage(html) {
  const full = html.replace(/(src=")\/\//g, '$1https://').replace(/srcset="[^"]*"/g, (s) => s.replace(/(^srcset="|,\s*)\/\//g, '$1https://'));
  if (!full.startsWith('<style data-wiki>')) return `<style>${SIMPLE}${LINKS}</style>${full}`;
  const n = full.indexOf('</style>') + 8;
  return `<!doctype html>${full.slice(0, n)}<style>${WIKI}${LINKS}</style><body class="skin-vector skin-vector-legacy"><div id="content" class="mw-body"><div id="bodyContent" class="vector-body"><div id="mw-content-text" class="mw-body-content">${full.slice(n)}</div></div></div>`;
}
