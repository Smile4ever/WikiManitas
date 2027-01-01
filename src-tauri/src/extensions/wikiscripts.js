// Runs the scripts that somebody loads on their own pages of a wiki, such as common.js. `wikiscripts.rs` puts them in this file:
// `files` has the texts, `names` the file for each way in which a script asks for another one, `pages` the pages themselves, and `start` what you chose.
(async ({ files, names, pages, start }) => {
  const mw = window.mw, $ = window.jQuery;
  // A script that is on two pages runs once.
  const ran = (window.wikimanitasRan ??= new Set());
  const run = (f) => {
    if (ran.has(f.key)) return true;
    ran.add(f.key);
    if (f.css) { document.head.append(Object.assign(document.createElement('style'), { textContent: f.text })); return true; }
    // A mistake in one does not stop the others. What a script makes at its top level stays its own.
    try { Function('wikimanitasWindow', `with (wikimanitasWindow) { (function () {\n${f.text}\n}).call(wikimanitasWindow); }\n//# sourceURL=${encodeURI(f.key)}`)(window); return true; } catch (e) { console.error(f.key, e); return false; }
  };
  const has = (name) => typeof name === 'string' && Object.hasOwn(names, name);
  const get = (name) => { if (has(name)) run(files[names[name]]); };
  Object.assign(window, { importScript: get, importScriptURI: get, importStylesheet: get, importStylesheetURI: get });
  const done = () => ($ ? $.Deferred().resolve().promise() : Promise.resolve());
  if (mw?.loader) {
    const { load, getScript } = mw.loader;
    mw.loader.load = function (name, ...more) { if (has(name)) get(name); else if (typeof name !== 'string' || !/^(https?:)?\/\/|^\//.test(name)) load.call(this, name, ...more); };
    mw.loader.getScript = function (name) { if (!has(name)) return getScript.call(this, name); get(name); return done(); };
    // On the wiki these are always there.
    const usual = ['mediawiki.api', 'mediawiki.user', 'mediawiki.util', 'mediawiki.storage', 'mediawiki.Title'];
    await Promise.race([Promise.resolve(mw.loader.using(usual)).catch((e) => console.error(e)), new Promise((ready) => setTimeout(ready, 8000))]);
  }
  if ($) { const { getScript } = $; $.getScript = function (name, then) { if (!has(name)) return getScript.apply(this, arguments); get(name); then?.(); return done(); }; }
  // Your own page decides when it loads something. When it fails halfway, what you chose comes all the same.
  for (const p of pages) if (!run(p)) for (const n of p.loads) run(files[n]);
  for (const n of start) run(files[n]);
  // MediaWiki says this when the text is there, also to a script that only listens now.
  const text = document.querySelector('#mw-content-text') ?? document.querySelector('.mw-parser-output');
  if (mw?.hook && $ && text && !window.wrappedJSObject?.wikimanitasText) { (window.wrappedJSObject ?? window).wikimanitasText = true; mw.hook('wikipage.content').fire($(text)); }
})
