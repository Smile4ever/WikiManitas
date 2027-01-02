import { call, shared } from './shared.svelte.js';
import { open, tabWiki } from './tabs.svelte.js';
// Links do nothing until followLinks has seen that it gets the clicks.
const LINKS = 'html:not([data-links]) :is(a,area){pointer-events:none}';
// For when the layout of the wiki cannot be fetched.
const SIMPLE =
  'body{font:15px/1.6 sans-serif;color:#202122;background:#fff;margin:16px;overflow-wrap:anywhere}a{color:#36c;text-decoration:none}a.new{color:#d73333}table{border-collapse:collapse;font-size:14px}.wikitable td,.wikitable th{border:1px solid #a2a9b1;padding:4px 8px}.infobox,.tright,figure{float:right;clear:right;margin:0 0 12px 16px;max-width:300px}img{max-width:100%;height:auto}.reference{font-size:.75em}.toccolours,.catlinks{border:1px solid #a2a9b1;background:#f8f9fa;padding:5px 8px}.toccolours ol{margin:4px 0}.catlinks{clear:both;margin-top:16px}.catlinks ul{display:inline;margin:0;padding:0}.catlinks li{display:inline-block;padding:0 6px;border-left:1px solid #a2a9b1}.catlinks li:first-child{border:0}.catlinks-allhidden,.mw-hidden-cats-hidden{display:none}';
// The skin also lays out the page around the article; here there is only the article.
const WIKI =
  'html,body{background:#fff!important;height:auto!important}body{margin:0!important;padding:14px 18px!important}#content{margin:0!important;padding:0!important;border:0!important}';
/** Makes the page HTML of a wiki ready for a closed-off iframe: the layout of the wiki if the core found it, full image addresses. */
export function previewPage(html) {
  const full = html
    .replace(/((?:src|poster)=")(?:http:)?\/\/(?=[a-z.]*wikimedia\.org|[a-z.]*wikipedia\.org)/g, '$1https://')
    .replace(/srcset="[^"]*"/g, (s) => s.replace(/(^srcset="|,\s*)\/\//g, '$1https://'));
  if (!full.startsWith('<style data-wiki>')) return `<style>${SIMPLE}${LINKS}</style>${full}`;
  const n = full.indexOf('</style>') + 8;
  return `<!doctype html>${full.slice(0, n)}<style>${WIKI}${LINKS}</style><body class="skin-vector skin-vector-legacy"><div id="content" class="mw-body"><div id="bodyContent" class="vector-body"><div id="mw-content-text" class="mw-body-content">${full.slice(n)}</div></div></div>`;
}

// Special pages have no text, and most files are on Wikimedia Commons. English works on every wiki; the rest are the names on the largest ones.
const NOT_HERE = [
  'special',
  'media',
  'file',
  'image',
  'speciaal',
  'bestand',
  'afbeelding',
  'spezial',
  'medium',
  'datei',
  'bild',
  'spécial',
  'média',
  'fichier',
  'especial',
  'medio',
  'archivo',
  'imagen',
  'speciale',
  'immagine',
  'multimédia',
  'ficheiro',
  'imagem',
  'specjalna',
  'plik',
  'grafika',
  'служебная',
  'медиа',
  'файл',
  'спеціальна',
  'медіа',
  'speciel',
  'fil',
  'spesial',
  'toiminnot',
  'tiedosto',
  'speciální',
  'soubor',
  'speciális',
  'fájl',
  'özel',
  'dosya',
  'istimewa',
  'berkas',
  'đặc biệt',
  'tập tin',
  '特殊',
  '特別',
  'ファイル',
  '文件',
  '档案',
  '檔案',
  '특수',
  '파일',
  'خاص',
  'ملف',
  'ویژه',
  'پرونده',
  'فائل',
  'מיוחד',
  'קובץ',
  'বিশেষ',
  'চিত্র',
  'विशेष',
  'चित्र',
];
/** Where a link in a preview goes: { anchor }, { title } for a page of this wiki, { url } for the browser, or null. origin: "https://nl.wikipedia.org". */
export function previewTarget(href, origin) {
  if (href.startsWith('#')) return { anchor: href.slice(1) };
  let u;
  try {
    u = new URL(href, origin);
  } catch {
    return null;
  }
  if (!/^https?:$/.test(u.protocol)) return null;
  const url = { url: u.href };
  if (u.origin !== origin) return url;
  const query = u.searchParams;
  // A red link leads to index.php; other addresses there are a history, an old version and so on.
  let title =
    u.pathname.startsWith('/wiki/') && !u.search
      ? u.pathname.slice(6)
      : query.has('redlink')
        ? encodeURIComponent(query.get('title') ?? '')
        : '';
  try {
    title = decodeURIComponent(title).replace(/_/g, ' ').trim();
  } catch {
    return url;
  }
  return !title || (title.includes(':') && NOT_HERE.includes(title.split(':')[0].trim().toLowerCase()))
    ? url
    : { title };
}
export const wikiOrigin = (wiki) => (wiki ? `https://${wiki}` : new URL(shared.inst.api_url).origin);
/** Opens what a link in a preview leads to: a page of the wiki in a tab, or in the browser with Ctrl, and another address in the browser. */
export function followTo(to, wiki, ctrl) {
  if (to?.title && ctrl) call('open_wiki', { wiki, title: to.title, view: true });
  else if (to?.title) open('page', { title: to.title }, to.title, wiki);
  else if (to?.url) call('open_web', { url: to.url });
}
/** Attach to the iframe of a preview: a click opens a page of the wiki in a tab, and another address in the browser. With Ctrl everything opens in the browser. A right-click gives the menu of a link, because the browser itself does not know tabs and windows of the app. Scripts in the preview stay off. */
export function followLinks(frame) {
  const loaded = () => {
    const doc = frame.contentDocument;
    if (!doc) return;
    const target = (e) => {
      const a = e.target.closest?.('a[href], area[href]'),
        wiki = frame.dataset.wiki ?? tabWiki();
      return a && { to: previewTarget(a.getAttribute('href'), wikiOrigin(wiki)), wiki };
    };
    const onSelection = (e) => {
      const s = doc.getSelection();
      return !!String(s) && s.containsNode(e.target, true);
    };
    const click = (e) => {
      const found = e.button > 1 ? null : target(e);
      if (!found) return;
      e.preventDefault();
      const { to, wiki } = found;
      if (to?.anchor) {
        let id = to.anchor;
        try {
          id = decodeURIComponent(id);
        } catch {
          /* not encoded */
        }
        doc.getElementById(id)?.scrollIntoView();
      } else followTo(to, wiki, e.ctrlKey || e.metaKey);
    };
    doc.addEventListener('click', click);
    doc.addEventListener('auxclick', click);
    // The window of the app does not see a click or a key that is pressed in here.
    doc.addEventListener('pointerdown', () => dispatchEvent(new Event('framepress')), true);
    doc.addEventListener('keydown', (e) => {
      if (
        (e.ctrlKey || e.altKey || e.metaKey || /^F\d/.test(e.key)) &&
        !dispatchEvent(new CustomEvent('framekey', { detail: e, cancelable: true }))
      )
        e.preventDefault();
    });
    doc.addEventListener('contextmenu', (e) => {
      // With Shift you get the ordinary menu, as elsewhere in the app. Selected text can be copied.
      if (e.shiftKey) return;
      const copy = onSelection(e) ? String(doc.getSelection()) : '',
        found = copy ? null : target(e);
      if (!copy && !found?.to?.title && !found?.to?.url) return;
      e.preventDefault();
      const r = frame.getBoundingClientRect(),
        a = e.target.getBoundingClientRect();
      const [x, y] = e.clientX || e.clientY ? [e.clientX, e.clientY] : [a.left, a.bottom];
      dispatchEvent(
        new CustomEvent('previewlink', {
          detail: { link: found && { ...found.to, wiki: found.wiki }, copy, from: frame, x: r.left + x, y: r.top + y },
        }),
      );
    });
    // Some versions of WebKit deliver no events from a document without scripts. A link would then load inside the preview.
    doc.addEventListener('wm-probe', () => doc.documentElement.setAttribute('data-links', ''), { once: true });
    doc.dispatchEvent(new Event('wm-probe'));
  };
  frame.addEventListener('load', loaded);
  return () => frame.removeEventListener('load', loaded);
}
