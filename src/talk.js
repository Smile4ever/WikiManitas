// A talk page as a conversation: which topics come first, what is new, and the document of one topic for a closed-off frame.
const escape = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const comments = (t) => t.items.filter((x) => x.heading === undefined);

/** What DiscussionTools adds for itself goes away, and a link becomes one of the wiki. This makes nothing safe: the frame does that. */
export const clean = (html) =>
  (html ?? '').replace(/<[a-z][^<>]*>/gi, (tag) =>
    tag.replace(/ data-(?:mw|parsoid)=(?:'[^']*'|"[^"]*")/g, '').replace(/( href=")\.\//, '$1/wiki/'),
  );

/** How the app remembers which comment an answer is for. */
export const keyOf = (t, x) => (x ? x.id || [t.heading, x.author, x.stamp].join('|') : `topic|${t.heading}`);
/** What the core needs to find that comment again. Without one it goes below everything in the topic. */
export const targetOf = (t, x) => ({
  id: x?.id ?? '',
  heading: t.heading,
  author: x?.author ?? '',
  stamp: x?.stamp ?? '',
});
/** The comments that can be answered here: somebody signed them, and they are on this page itself. */
export const answerable = (t) => comments(t).filter((x) => x.author && !x.elsewhere);
/**
 * The comment that belongs to a key, or the topic itself.
 * @returns {{ t: any, x?: any } | null}
 */
export function find(topics, key) {
  for (const t of topics) {
    if (keyOf(t) === key) return { t };
    const x = answerable(t).find((y) => keyOf(t, y) === key);
    if (x) return { t, x };
  }
  return null;
}

export const latest = (t) => comments(t).reduce((m, x) => (x.time > m ? x.time : m), '');
/** The newest moment on the page, up to where you have read it now. */
export const newest = (topics) => topics.reduce((m, t) => (latest(t) > m ? latest(t) : m), '');
/** Since your last visit, and not your own. On the first visit nothing is marked. */
export const isNew = (x, since, own) => !!since && x.time > since && x.author !== own;
export const news = (t, since, own) => comments(t).filter((x) => isNew(x, since, own)).length;
export const people = (t) =>
  new Set(
    comments(t)
      .map((x) => x.author)
      .filter(Boolean),
  ).size;
export const count = (t) => comments(t).length;

const words = (html) =>
  (html ?? '')
    .replace(/<[^>]*>/g, ' ')
    .replace(/&nbsp;/g, ' ')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&amp;/g, '&')
    .replace(/\s+/g, ' ')
    .trim();
const simple = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
/**
 * The topics to show. `order`: 'new' for the last activity first, 'page' as on the page.
 * @param {any[]} topics
 * @param {{ order?: string, text?: string, only?: boolean, since?: string, own?: string }} [options]
 */
export function arrange(topics, { order = 'new', text = '', only = false, since, own } = {}) {
  const q = simple(text.trim());
  const shown = topics.filter(
    (t) =>
      (!only || news(t, since, own)) &&
      (!q ||
        simple(
          [t.heading, words(t.intro), ...t.items.flatMap((x) => [x.heading ?? '', x.author ?? '', words(x.html)])].join(
            ' ',
          ),
        ).includes(q)),
  );
  // What is above the first heading, mostly templates, stays at the top.
  if (order === 'new')
    return shown
      .map((t, n) => [t, n])
      .sort(
        ([a, n], [b, m]) =>
          Number(!!a.heading) - Number(!!b.heading) || (latest(a) < latest(b) ? 1 : latest(a) > latest(b) ? -1 : m - n),
      )
      .map(([t]) => t);
  return shown;
}
/** What is above the first heading, when nobody talks there: templates and links that belong to the page, not to a topic. */
export const isHeader = (t) => !t.heading && !count(t);
/** That part when there is something to see in it. */
export const headerOf = (topics) =>
  topics.find(
    (t) =>
      isHeader(t) &&
      (words((t.intro ?? '').replace(/<style\b.*?<\/style>/gis, '')) || /<(?:img|video|audio)\b/i.test(t.intro)),
  );
/**
 * The topics that are open when you come to the page: the three with the latest activity.
 * @type {(topics: any[], options?: { since?: string, own?: string }) => any[]}
 */
export const openFirst = (topics, { since, own } = {}) =>
  arrange(topics, { since, own })
    .filter((t) => t.heading || news(t, since, own))
    .slice(0, 3)
    .map((t) => t.id);
/** The first words of a comment. */
export const begin = (x, most = 90) => {
  const w = words(x.html);
  return w.length > most ? `${w.slice(0, most).trimEnd()}…` : w;
};

const ARCHIVE =
  /archi(?:v|w|ef)|arsip|arkiv|arquivo|arşiv|архив|архів|أرشيف|بایگانی|وثق|ארכיון|αρχείο|過去ログ|アーカイブ|存档|存檔|归档|보존|लेखागार|पुरालेख|আর্কাইভ|সংগ্রহশালা|lưu/i;
/** Below another page with a name such as "Archive 3": that page, where a new message belongs. */
export function archiveOf(title) {
  const n = title.indexOf('/');
  return n > 0 && ARCHIVE.test(title.slice(n + 1)) ? title.slice(0, n) : '';
}
const WORDS = {
  nl: 'Archief',
  de: 'Archiv',
  fr: 'Archives',
  es: 'Archivo',
  it: 'Archivio',
  pt: 'Arquivo',
  pl: 'Archiwum',
  sv: 'Arkiv',
  ru: 'Архив',
  uk: 'Архів',
  id: 'Arsip',
  vi: 'Lưu trữ',
  ja: '過去ログ',
  zh: '存档',
  ar: 'أرشيف',
  arz: 'أرشيف',
  fa: 'بایگانی',
  hi: 'पुरालेख',
  bn: 'আর্কাইভ',
  ur: 'وثق',
};
/** How archives by year are called on this talk page, and the page that lists the archives ('' if there is none). Names that are there already are followed. */
export function archiveNames(title, below, language) {
  const subs = below
    .filter((x) => x.startsWith(`${title}/`))
    .map((x) => x.slice(title.length + 1))
    .filter((x) => ARCHIVE.test(x));
  const years = subs.filter((x) => /^\D*20\d\d$/.test(x)).sort((a, b) => a.slice(-4) - b.slice(-4));
  const list = subs.filter((x) => !/[\d/]/.test(x)).sort((a, b) => a.length - b.length)[0];
  return {
    name: years.length ? `${years.at(-1).slice(0, -4)}%%year%%` : `${list ?? WORDS[language] ?? 'Archive'} %%year%%`,
    list: list ? `${title}/${list}` : '',
  };
}
/** The topics from before this year, per year, with their number on the page. */
export function byYear(topics, now) {
  const all = new Map();
  topics.forEach((t, n) => {
    if (t.year && t.year < now) all.set(t.year, [...(all.get(t.year) ?? []), { ...t, n }]);
  });
  return [...all].sort(([a], [b]) => a - b).map(([year, list]) => ({ year, topics: list }));
}
export const inOrder = (titles) => [...titles].sort(new Intl.Collator(undefined, { numeric: true }).compare);

const RTL = /^(?:ar|arc|arz|azb|ckb|dv|fa|glk|he|ks|lrc|mzn|nqo|pnb|ps|sd|ug|ur|yi)$/;
// A comment stays in its own box, so that what one person wrote cannot cover the name or the words of another.
const STYLE = `<style>
html{overflow:hidden}body{margin:0!important;padding:10px 14px!important;font:15px/1.55 sans-serif}
.wm-c{margin:0 0 10px;margin-inline-start:calc(min(var(--d),8) * min(22px,4vw));padding:2px 0 2px 11px;border-inline-start:2px solid #c8ccd1}
.wm-c.wm-new{border-color:#36c}.wm-who{margin:0;font-size:13px;color:#54595d}.wm-who b{color:#202122}.wm-who i{padding:0 6px;border-radius:8px;background:#36c;color:#fff;font-style:normal}
.wm-t{contain:content;overflow:auto;position:relative;overflow-wrap:anywhere}.wm-t>p{margin:.25em 0}
.wm-s{margin:16px 0 8px;font:600 16px sans-serif}button{padding:1px 9px;border:1px solid #a2a9b1;border-radius:5px;background:#f8f9fa;color:#202122;font:13px sans-serif;cursor:pointer}
</style>`;
/**
 * The HTML of one topic. Everything from the wiki goes in a frame without scripts; the button `data-reply` says which comment it is about.
 * `words`: the texts on the screen; `when` writes a time.
 * @param {any} t
 * @param {{ language?: string, since?: string, own?: string, when?: (time: string) => string, words: Record<string, string>, canReply?: boolean }} options
 */
export function topicHtml(t, { language = 'en', since, own, when = (x) => x, words: w, canReply = true }) {
  const parts = t.items.map((x, n) => {
    if (x.heading !== undefined)
      return `<h3 class="wm-s" dir="auto">${escape(x.heading)}</h3>${x.html ? `<div class="wm-t mw-parser-output" dir="auto">${clean(x.html)}</div>` : ''}`;
    const fresh = isNew(x, since, own),
      can = canReply && x.author && !x.elsewhere;
    return (
      `<div class="wm-c${fresh ? ' wm-new' : ''}" style="--d:${Math.max(0, (Number(x.depth) || 1) - 1)}"><p class="wm-who"><b dir="auto">${escape(x.author || w.nobody)}</b> ${escape(x.time ? when(x.time) : x.stamp)}${fresh ? ` <i>${escape(w.fresh)}</i>` : ''}</p>` +
      `<div class="wm-t mw-parser-output" dir="auto">${clean(x.html)}</div>${can ? `<button type="button" data-reply="${n}" aria-label="${escape(`${w.reply}: ${x.author}`)}">${escape(w.reply)}</button>` : x.elsewhere ? `<p class="wm-who">${escape(x.elsewhere === '?' ? w.elsewhere : `${w.elsewhere}: ${x.elsewhere}`)}</p>` : ''}</div>`
    );
  });
  const intro = t.intro ? `<div class="wm-t mw-parser-output" dir="auto">${clean(t.intro)}</div>` : '';
  return `${STYLE}<div dir="${RTL.test(language) ? 'rtl' : 'ltr'}">${intro}${parts.join('')}</div>`;
}
