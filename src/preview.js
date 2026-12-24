import { call, shared } from './shared.svelte.js';
import { open, tabWiki } from './tabs.svelte.js';
// Links do nothing until followLinks has seen that it gets the clicks.
const LINKS = 'html:not([data-links]) :is(a,area){pointer-events:none}';
// For when the layout of the wiki cannot be fetched.
const SIMPLE = 'body{font:15px/1.6 sans-serif;color:#202122;background:#fff;margin:16px;overflow-wrap:anywhere}a{color:#36c;text-decoration:none}a.new{color:#d73333}table{border-collapse:collapse;font-size:14px}.wikitable td,.wikitable th{border:1px solid #a2a9b1;padding:4px 8px}.infobox,.tright,figure{float:right;clear:right;margin:0 0 12px 16px;max-width:300px}img{max-width:100%;height:auto}.reference{font-size:.75em}';
// The skin also lays out the page around the article; here there is only the article.
const WIKI = 'html,body{background:#fff!important;height:auto!important}body{margin:0!important;padding:14px 18px!important}#content{margin:0!important;padding:0!important;border:0!important}';
/** Makes the page HTML of a wiki ready for a closed-off iframe: the layout of the wiki if the core found it, full image addresses. */
export function previewPage(html) {
  const full = html.replace(/((?:src|poster)=")(?:http:)?\/\/(?=[a-z.]*wikimedia\.org|[a-z.]*wikipedia\.org)/g, '$1https://').replace(/srcset="[^"]*"/g, (s) => s.replace(/(^srcset="|,\s*)\/\//g, '$1https://'));
  if (!full.startsWith('<style data-wiki>')) return `<style>${SIMPLE}${LINKS}</style>${full}`;
  const n = full.indexOf('</style>') + 8;
  return `<!doctype html>${full.slice(0, n)}<style>${WIKI}${LINKS}</style><body class="skin-vector skin-vector-legacy"><div id="content" class="mw-body"><div id="bodyContent" class="vector-body"><div id="mw-content-text" class="mw-body-content">${full.slice(n)}</div></div></div>`;
}

/** Where a link in a preview goes: { anchor }, { title } for a page of this wiki, { url } for the browser, or null. origin: "https://nl.wikipedia.org". */
export function previewTarget(href, origin) {
  if (href.startsWith('#')) return { anchor: href.slice(1) };
  let u;
  try { u = new URL(href, origin); } catch { return null; }
  if (!/^https?:$/.test(u.protocol)) return null;
  const url = { url: u.href };
  if (u.origin !== origin) return url;
  const query = u.searchParams;
  // A red link leads to index.php; other addresses there are a history, an old version and so on.
  let title = u.pathname.startsWith('/wiki/') && !u.search ? u.pathname.slice(6) : query.has('redlink') ? encodeURIComponent(query.get('title') ?? '') : '';
  try { title = decodeURIComponent(title).replace(/_/g, ' ').trim(); } catch { return url; }
  // Special pages have no text, and most files are on Wikimedia Commons.
  return !title || /^(?:special|speciaal|media|file|bestand|image|afbeelding):/i.test(title) ? url : { title };
}
/** Attach to the iframe of a preview: a click opens a page of the wiki in a tab, and another address in the browser. Scripts in the preview stay off. */
export function followLinks(frame) {
  const loaded = () => {
    const doc = frame.contentDocument;
    if (!doc) return;
    const click = (e) => {
      const a = e.target.closest?.('a[href], area[href]');
      if (!a || e.button > 1) return;
      e.preventDefault();
      const wiki = tabWiki();
      const to = previewTarget(a.getAttribute('href'), wiki ? `https://${wiki}` : new URL(shared.inst.api_url).origin);
      if (to?.anchor) {
        let id = to.anchor;
        try { id = decodeURIComponent(id); } catch { /* not encoded */ }
        doc.getElementById(id)?.scrollIntoView();
      } else if (to?.title) open('page', { title: to.title }, to.title, wiki);
      else if (to?.url) call('open_web', { url: to.url });
    };
    doc.addEventListener('click', click);
    doc.addEventListener('auxclick', click);
    // Some versions of WebKit deliver no events from a document without scripts. A link would then load inside the preview.
    doc.addEventListener('wm-probe', () => doc.documentElement.setAttribute('data-links', ''), { once: true });
    doc.dispatchEvent(new Event('wm-probe'));
  };
  frame.addEventListener('load', loaded);
  return () => frame.removeEventListener('load', loaded);
}
