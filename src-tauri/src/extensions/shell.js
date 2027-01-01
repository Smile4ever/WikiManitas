// The frame around a preview in which extensions work. It has an address of its own and a sandbox, so nothing here reaches the app itself.
(() => {
  const app = parent, here = document.currentScript.src.replace(/shell\.js$/, '');
  const post = (m) => app.postMessage({ wikimanitas: 0, ...m }, '*');
  let address, started = false;
  // An extension can put its own functions for the internet in the place of those of the page. The first ones stay known here.
  const real = fetch.bind(window);
  Object.defineProperty(window, 'wikimanitasFetch', { value: real });
  /** The extension whose scripts use `mw`: what they ask from the wiki goes through the app, with its permissions. */
  let owner;
  /** Where the extensions have something for the menu, such as 'page' and 'link'. */
  let menus = [];
  /** This frame stands for a screen of the app, which is not in view here. It hears what you click and press there, and the app does the scrolling. */
  let screen = false, room = [0, 0];
  /** The global object for one extension: its own `browser` and variables, the address of the page on the wiki, and the rest of the window. */
  function world(api) {
    const own = Object.create(null), bound = new Map();
    // Going to another address is for the app: this frame stays where it is.
    const go = (to) => post({ click: new URL(to, address).href });
    const place = new Proxy(address, {
      get: (u, k) => (k === 'assign' || k === 'replace' ? go : k === 'reload' ? () => {} : typeof u[k] === 'function' ? u[k].bind(u) : u[k]),
      set(u, k, v) { if (k === 'href') go(v); else { const next = new URL(u); next[k] = v; go(next); } return true; },
    });
    const global = new Proxy(own, {
      has: (_, k) => k in own || k in window,
      get(_, k) {
        if (k in own) return own[k];
        const v = window[k];
        // A function of the browser itself, such as setTimeout, only works on the real window. Classes have a prototype.
        if (typeof v !== 'function' || Object.hasOwn(v, 'prototype')) return v;
        if (bound.get(k)?.from !== v) bound.set(k, { from: v, f: v.bind(window) });
        return bound.get(k).f;
      },
      set(_, k, v) { if (k === 'location') go(v); else own[k] = v; return true; },
    });
    // A script here sees itself as the window, so a message from the page comes from there too. `wrappedJSObject` is what the page itself sees.
    const heard = new Map(), seen = (e) => new Proxy(e, { get: (t, k) => (k === 'source' && t.source === window ? global : typeof t[k] === 'function' ? t[k].bind(t) : t[k]) });
    Object.assign(own, {
      addEventListener(kind, f, how) { if (kind === 'message' && typeof f === 'function' && !heard.has(f)) heard.set(f, (e) => f.call(global, seen(e))); addEventListener(kind, kind === 'message' ? heard.get(f) ?? f : f, how); },
      removeEventListener(kind, f, how) { removeEventListener(kind, kind === 'message' ? heard.get(f) ?? f : f, how); },
      wrappedJSObject: window, cloneInto: (v) => v, exportFunction: (f, to, how) => { if (how?.defineAs) to[how.defineAs] = f; return f; },
    });
    if (screen) {
      const scroll = (by) => (a, b) => post({ scroll: { by, ...(a && typeof a === 'object' ? { left: a.left, top: a.top, smooth: a.behavior === 'smooth' } : { left: a, top: b }) } });
      Object.assign(own, { scrollBy: scroll(true), scrollTo: scroll(false), scroll: scroll(false) });
    }
    Object.assign(own, api.globals ?? { browser: api, chrome: api }, { location: place, window: global, self: global, globalThis: global, top: global, parent: global, frames: global });
    return global;
  }
  /** What the scripts of an extension made at their top level. As in Firefox this is not a part of `window`: a function
   *  `getSelection` of its own leaves `window.getSelection` alone. */
  const tops = new Map(), made = (slot) => tops.get(slot) ?? tops.set(slot, Object.create(null)).get(slot);
  /** Puts it there, for the next scripts of the same extension. Called for each name before the script itself runs. */
  const share = (global, top) => (name, get, set) => {
    let v;
    try { v = get(); } catch (e) {
      // A `let` or `const` that comes later in the script. Otherwise there is no such name.
      if (!/initiali[sz]ation/.test(e.message)) return;
      Object.defineProperty(top, name, { get, set, configurable: true, enumerable: true });
      return;
    }
    const from = name in top ? top : name in global ? global : null;
    // Not made here, but by the page or an earlier script.
    if (from && v === from[name]) return;
    // `var a = a || {}` keeps what an earlier script put there.
    if (v === undefined && (from === top || Object.hasOwn(global, name))) set(from[name]);
    Object.defineProperty(top, name, { get, set, configurable: true, enumerable: true });
  };
  /** The world of each extension, by its number: all its scripts on this page share it. `ran` is for the answer of `scripting`. */
  const worlds = new Map(), apis = new Map(), begun = new Set();
  Object.defineProperty(window, 'wikimanitasWorld', {
    value: (slot, api, run, ran) => {
      if (!worlds.has(slot)) {
        apis.set(slot, api()); worlds.set(slot, world(apis.get(slot)));
        const { fetch, XMLHttpRequest } = apis.get(slot).globals ?? {};
        if (slot === owner && fetch) Object.assign(window, { fetch, XMLHttpRequest });
      }
      const answer = (m) => post({ ran, ...m });
      // In a browser, a script of an extension is not one of the page.
      if (!ran) { Object.defineProperty(document, 'currentScript', { value: null, configurable: true }); try { run(worlds.get(slot), made(slot), share(worlds.get(slot), made(slot))); } finally { delete document.currentScript; } return; }
      begun.add(ran);
      (async () => run(worlds.get(slot), made(slot)))().then((v) => answer({ value: v === undefined ? undefined : JSON.parse(JSON.stringify(v)) })).catch((e) => answer({ error: String(e?.message ?? e) }));
    },
  });

  const load = (src) => new Promise((done) => {
    const s = document.createElement('script');
    Object.assign(s, { src, async: false, onload: done, onerror: done });
    document.head.append(s);
  });
  /** Runs what an extension asks for with `scripting`: files of its own, or the text of a function.
   *  `user` is for `userScripts`: a list of texts and files, in a world without the functions of the extension. `talk` lets them send messages to it. */
  async function inject({ id, slot, files, func, args, user, talk }) {
    try {
      if (files) {
        for (const f of files) await load(`${here}x${slot}/${f.split('/').map(encodeURIComponent).join('/')}`);
        post({ ran: id });
        return;
      }
      if (!worlds.has(slot)) await load(`${here}x${slot}/`);
      if (!worlds.has(slot)) throw new Error('The extension is not there');
      let where = slot;
      if (user) {
        where = `${slot} user`;
        const { message } = apis.get(slot), runtime = { sendMessage: (...a) => message(...a) };
        if (!worlds.has(where)) worlds.set(where, world({ globals: talk ? { browser: { runtime }, chrome: { runtime } } : {} }));
        const texts = await Promise.all(user.map(async (s) => { if (s.code !== undefined) return s.code; const r = await real(s.href); if (!r.ok) throw new Error('A script is not in the extension'); return r.text(); }));
        func = `function () {\n${texts.join('\n;\n')}\n}`;
      }
      const code = `wikimanitasWorld(${JSON.stringify(where)}, null, function (world, made) { with (world) with (made) { return (${func}\n).apply(world, ${JSON.stringify(args ?? [])}); } }, ${id});`;
      const url = URL.createObjectURL(new Blob([code], { type: 'text/javascript' }));
      await load(url);
      URL.revokeObjectURL(url);
      // With a mistake in the way it is written, it never began.
      if (!begun.delete(id)) throw new Error('This function cannot be read');
    } catch (e) { post({ ran: id, error: String(e?.message ?? e) }); }
  }
  /** Layout of an extension: a file of its own or a text. `mine` is what to look for when it goes away again. */
  function dress({ slot, href, text, off }) {
    const mine = `${slot} ${href ?? text}`;
    if (off) { for (const s of document.querySelectorAll('[data-extension]')) if (s.dataset.extension === mine) s.remove(); return; }
    const s = document.createElement(href ? 'link' : 'style');
    if (href) Object.assign(s, { rel: 'stylesheet', href }); else s.textContent = text;
    s.dataset.extension = mine;
    document.head.append(s);
  }
  // Text in a new <script>, which the policy blocks. Only of one that a script made: not of one that was in a text of the wiki.
  const fresh = new WeakSet(), create = document.createElement;
  document.createElement = function (...a) { const e = create.apply(this, a); if (e.localName === 'script') fresh.add(e); return e; };
  new MutationObserver((all) => {
    for (const { addedNodes } of all) for (const n of addedNodes) for (const s of n.localName === 'script' ? [n] : n.querySelectorAll?.('script') ?? []) {
      if (!fresh.delete(s) || s.src || !/^$|javascript/.test(s.type)) continue;
      try { (0, eval)(s.textContent); } catch (e) { console.error(e); }
    }
  }).observe(document, { subtree: true, childList: true });
  /** What is around the text on the wiki, where extensions look for something or add to it. You only see it when they do. */
  const AROUND = '.wikimanitas-quiet{position:absolute!important;width:1px;height:1px;margin:0;overflow:hidden;clip-path:inset(50%)}#mw-navigation{font-size:13px}#mw-navigation h3,#mw-navigation [data-own]{display:none}#mw-navigation ul{margin:0 0 8px;padding:0;list-style:none;display:flex;flex-wrap:wrap;gap:4px 14px}';
  function around() {
    const content = document.getElementById('content');
    if (!content || document.getElementById('firstHeading') || !/^\/wiki\/./.test(address.pathname)) return;
    const name = address.pathname.slice(6), title = (() => { try { return decodeURIComponent(name).replace(/_/g, ' '); } catch { return name; } })();
    const e = (tag, about, ...inside) => { const x = document.createElement(tag); for (const [k, v] of Object.entries(about)) x.setAttribute(k, v); x.append(...inside); return x; };
    const item = config?.wgWikibaseItemId, at = (q) => `/w/index.php?title=${name}&${q}`;
    const links = (id, all) => e('div', { id, class: 'mw-portlet vector-menu portal' }, e('h3', {}, id), e('div', { class: 'vector-menu-content body' }, e('ul', { class: 'vector-menu-content-list' }, ...all.filter(Boolean).map(([one, href]) => e('li', { id: one, 'data-own': '' }, e('a', { href }, e('span', {}, one)))))));
    const heading = e('h1', { id: 'firstHeading', class: 'firstHeading mw-first-heading wikimanitas-quiet' }, e('span', { class: 'mw-page-title-main' }, title));
    new MutationObserver((_, o) => { heading.classList.remove('wikimanitas-quiet'); o.disconnect(); }).observe(heading, { childList: true, subtree: true, characterData: true });
    const navigation = e('div', { id: 'mw-navigation' },
      e('div', { id: 'mw-head' }, links('p-personal', []), links('p-namespaces', [['ca-nstab-main', address.pathname], ['ca-talk', `/wiki/${config?.wgNamespaceNumber ? name : `Talk:${name}`}`]]), links('p-views', [['ca-view', address.pathname], ['ca-edit', at('action=edit')], ['ca-history', at('action=history')]]), links('p-cactions', [])),
      e('div', { id: 'mw-panel' }, links('p-tb', [['t-whatlinkshere', `/wiki/Special:WhatLinksHere/${name}`], ['t-permalink', at(`oldid=${config?.wgRevisionId ?? 0}`)], ['t-info', at('action=info')], item && ['t-wikibase', `https://www.wikidata.org/wiki/Special:EntityPage/${item}`]])));
    content.prepend(heading, navigation);
    document.getElementById('bodyContent')?.prepend(e('div', { id: 'siteSub', class: 'wikimanitas-quiet' }), e('div', { id: 'contentSub' }));
    const { lang = '', dir = '' } = document.querySelector('.mw-parser-output') ?? {};
    Object.assign(document.documentElement, { lang: lang || address.hostname.split('.')[0], dir: dir || 'ltr' });
    document.documentElement.classList.add('client-js');
    const page = decodeURIComponent(name).replace(/[^\p{L}\p{N}-]+/gu, '_'), ns = config?.wgNamespaceNumber ?? 0;
    document.body.classList.add('mediawiki', dir || 'ltr', `sitedir-${dir || 'ltr'}`, 'action-view', `ns-${ns}`, ns % 2 ? 'ns-talk' : 'ns-subject', `page-${page}`, `rootpage-${page}`);
  }
  let config;
  /** The loader of MediaWiki itself, as on the wiki. It gives `mw`, and gets the modules that a script asks for. */
  async function mediawiki({ slot, config: about, loader }) {
    owner = slot; config = about;
    Object.assign(window, { RLCONF: about, RLSTATE: { 'user.options': 'loading', site: 'ready', 'site.styles': 'ready', user: 'ready', 'user.styles': 'ready', noscript: 'ready' }, RLPAGEMODULES: [] });
    await Promise.race([load(loader), new Promise((done) => setTimeout(done, 8000))]);
    if (!window.mw?.loader) return;
    // On the wiki this is a part of the page.
    mw.loader.impl?.(() => ['user.options@', () => { mw.user?.tokens?.set?.({ csrfToken: '+\\', patrolToken: '+\\', watchToken: '+\\' }); }]);
    // `using` itself comes later, with one of these modules.
    await Promise.race([new Promise((done) => RLQ.push([['jquery', 'mediawiki.base', 'mediawiki.util'], done])), new Promise((done) => setTimeout(done, 8000))]);
  }
  /** Puts the page in place. Scripts in it do not run: DOMParser switches them off, and the policy of this frame allows none. */
  function show(html, title, keep) {
    const next = new DOMParser().parseFromString(html, 'text/html');
    document.title = title;
    const styles = [...next.head.querySelectorAll('style')].map((s) => s.textContent).join('\n');
    let style = document.querySelector('style[data-page]');
    if (!style) { style = document.createElement('style'); style.dataset.page = ''; document.head.append(style); }
    if (style.textContent !== styles) style.textContent = styles;
    const top = document.scrollingElement.scrollTop;
    document.body.className = next.body.className;
    document.body.replaceChildren(...next.body.childNodes);
    around();
    document.scrollingElement.scrollTop = keep ? top : 0;
  }
  /** Until `follow` is there, a script that clicks a link must not send this frame elsewhere. */
  const early = (e) => { if (e.target.closest?.('a[href], area[href]')) e.preventDefault(); };
  async function begin({ url, scripts, styles, mw, screen: of }) {
    started = true;
    screen = !!of;
    if (screen) {
      // The keyboard is in the app. The size is that of what scrolls there.
      document.hasFocus = () => true;
      for (const [n, k] of ['scrollWidth', 'scrollHeight'].entries()) Object.defineProperty(document.documentElement, k, { get: () => room[n], configurable: true });
    }
    addEventListener('click', early);
    address = new URL(url);
    // What the page says about itself is the address on the wiki, not the one of this frame.
    for (const [k, v] of Object.entries({ URL: () => address.href, documentURI: () => address.href, domain: () => address.hostname, referrer: () => '' })) Object.defineProperty(document, k, { get: v, configurable: true });
    // Links are relative to the wiki.
    const base = document.createElement('base');
    base.href = url;
    document.head.prepend(base);
    for (const s of styles ?? []) dress(s);
    document.head.append(Object.assign(document.createElement('style'), { textContent: AROUND }));
    if (mw) config = mw.config;
    return async () => {
      if (mw) await mediawiki(mw).catch((e) => console.error(e));
      await Promise.all(scripts.map((s) => load(here + s)));
      return follow();
    };
  }
  /** Something you clicked or pressed on a screen of the app, for the scripts here. Of what was under the mouse they only see a link or a picture. */
  function echo({ type, link, image, room: now, keyCode, ...how }) {
    if (now) room = now;
    const key = type.startsWith('key');
    let at = document.body;
    if (!key && (link || image)) {
      const a = link && Object.assign(document.createElement('a'), { href: link }), i = image && Object.assign(document.createElement('img'), { src: image });
      if (a && i) a.append(i);
      at.replaceChildren(a || i);
      at = i || a;
    }
    const e = new (key ? KeyboardEvent : MouseEvent)(type, { ...how, view: window, bubbles: true, cancelable: true, composed: true });
    // Not every webview takes these two when it makes the event.
    if (key) for (const k of ['keyCode', 'which']) Object.defineProperty(e, k, { value: keyCode });
    at.dispatchEvent(e);
  }
  /** Links go to the app. After the scripts of the extensions, so that they can keep a click for themselves. */
  async function follow() {
    const link = (e) => (e.defaultPrevented ? null : e.target.closest?.('a[href], area[href]'));
    const click = (e) => {
      // On the page of a change: the app does what this button does on the wiki.
      const act = e.button || e.defaultPrevented ? null : e.target.closest?.('[data-act]');
      if (act) { e.preventDefault(); post({ act: act.dataset.act }); return; }
      const a = e.button > 1 ? null : link(e);
      if (!a) return;
      e.preventDefault();
      const href = a.getAttribute('href');
      if (!href.startsWith('#')) { post({ click: href, ctrl: e.ctrlKey || e.metaKey }); return; }
      let id = href.slice(1);
      try { id = decodeURIComponent(id); } catch { /* not encoded */ }
      document.getElementById(id)?.scrollIntoView();
    };
    const loaded = async () => {
      if (document.readyState !== 'complete') await new Promise((done) => addEventListener('load', done, { once: true }));
      post({ ready: true });
    };
    removeEventListener('click', early);
    // The app itself does what a click on its screen has to do.
    if (screen) { for (const kind of ['click', 'auxclick']) addEventListener(kind, early); await loaded(); return; }
    addEventListener('click', click);
    addEventListener('auxclick', click);
    addEventListener('contextmenu', (e) => {
      // What is in a field for a password is for nobody.
      if (e.shiftKey || e.defaultPrevented || e.target.type === 'password') return;
      const text = String(getSelection()), image = e.target.closest?.('img')?.src, under = link(e);
      const media = e.target.closest?.('video, audio'), field = e.target.closest?.('textarea, input:not([type=button], [type=submit], [type=checkbox], [type=radio]), [contenteditable]');
      const a = under && !under.getAttribute('href').startsWith('#') ? under : null;
      const on = [a && 'link', image && 'image', media?.localName, field && 'editable', text && 'selection'].filter(Boolean);
      // Something of an extension fits here. Otherwise the ordinary menu is more useful, except on a link.
      const offered = menus.includes('all') || (on.length ? on : ['page']).some((c) => menus.includes(c));
      // Selected text gets the menu of the app, with "Copy".
      if (!offered && (field ? !a || text : !a && !text)) return;
      e.preventDefault();
      const r = e.target.getBoundingClientRect();
      const [x, y] = e.clientX || e.clientY ? [e.clientX, e.clientY] : [r.left, r.bottom];
      post({ menu: a?.getAttribute('href') ?? '', text, linkText: a?.textContent.trim(), image, media: media && { mediaType: media.localName, srcUrl: media.currentSrc || media.src }, editable: !!field, target: Math.round(e.timeStamp), modifiers: [e.shiftKey && 'Shift', e.altKey && 'Alt', e.ctrlKey && 'Ctrl', e.metaKey && 'Command'].filter(Boolean), on: on.length ? on : ['page'], x, y });
    });
    // The app does not see a click here, which closes what floats over the screen.
    addEventListener('pointerdown', (e) => { if (e.isTrusted) post({ press: true }); }, true);
    // The app does not see the keys that are pressed here, so it gets those for tabs and for the shortcuts of extensions.
    addEventListener('keydown', (e) => {
      if (e.defaultPrevented || !(e.ctrlKey || e.altKey || e.metaKey || /^F\d/.test(e.key))) return;
      // The app does something else with these than a browser: F5 would load the whole app again.
      if (/^F[15]$/.test(e.key) || ((e.ctrlKey || e.metaKey) && !e.altKey && (/^([ntrwp]|Tab)$/i.test(e.key) || /^Digit[1-9]/.test(e.code)))) e.preventDefault();
      if (!e.repeat) post({ keys: { code: e.code, key: e.key, ctrlKey: e.ctrlKey, altKey: e.altKey, shiftKey: e.shiftKey, metaKey: e.metaKey } });
    });
    document.documentElement.setAttribute('data-links', '');
    await loaded();
  }
  addEventListener('message', async (e) => {
    const m = e.data;
    if (e.source !== app || m?.wikimanitas !== 0) return;
    e.stopImmediatePropagation();
    // A key that was pressed in the app, for a page that is not in view.
    if (m.key) { for (const kind of ['keydown', 'keyup']) document.body.dispatchEvent(new KeyboardEvent(kind, { ...m.key, bubbles: true, cancelable: true })); return; }
    if (m.echo) { echo(m.echo); return; }
    if (m.menus) { menus = m.menus; return; }
    if (m.run) { inject(m.run); return; }
    if (m.dress) { dress(m.dress); return; }
    const scripts = started ? null : await begin(m);
    show(m.html, m.title, m.keep);
    scripts?.();
  });
  addEventListener('DOMContentLoaded', () => post({ hello: true }));
})();
