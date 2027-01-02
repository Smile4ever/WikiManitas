// Receives every message of the frames with extensions, and decides what happens with it.
import { followTo, previewTarget, wikiOrigin } from './preview.js';
import { choose, open as openScreen, tabs } from './tabs.svelte.js';
import { templateLink } from './templatelink.js';
import { API } from './webext-api.js';
import { inside, ready, starting } from './webext-attach.svelte.js';
import { shortcut } from './webext-buttons.svelte.js';
import { answered, frames, plain, send } from './webext-frames.js';
import { insteadMenu, pageMenu } from './webext-menus.js';
import { shown } from './webext-panels.svelte.js';
import { onPort } from './webext-ports.js';
import { needs, pageAddress } from './webext-where.js';

/** Opens a page in the editor with a template on top. Nothing is published: SinglePage.svelte puts it in the text. */
function putOnTop({ title, top }, wiki) {
  const t = tabs.list.find((y) => y.kind === 'page' && y.wiki === wiki && y.s.id && y.name === title);
  if (t) {
    t.s.top = top;
    choose(t.id);
  } else openScreen('page', { title, top }, title, wiki);
}
/** You clicked on a link in a page of the wiki. */
function clicked(f, { click, ctrl }) {
  const origin = wikiOrigin(f.wiki),
    template = !ctrl && templateLink(click, origin);
  if (template) putOnTop(template, f.wiki);
  else followTo(previewTarget(click, origin), f.wiki, !!ctrl);
}
/** A message of the frame around a page itself (shell.js), not of an extension. */
function fromPage(w, f, m) {
  if (f.kind !== 'content') return;
  if (m.hello) f.hello();
  else if (m.ready) ready(w, f);
  else if (m.ran) answered(m.ran, w, 0, m);
  else if (m.scroll) f.scroll?.(m.scroll);
  else if (typeof m.act === 'string') f.act?.(m.act);
  else if (f.act && /[?&]diff=next$/.test(m.click)) f.act('next');
  else if (typeof m.click === 'string') clicked(f, m);
  else if (typeof m.menu === 'string') pageMenu(f, m);
}
/** A page of an extension tells its address and its title. */
function located(x, f, { hello, at, title }) {
  // After loading again, messages wait until its scripts are there.
  if (hello) f.ready = false;
  if (f.kind === 'options') f.url = pageAddress(x, at);
  const t = f.view === 'tab' && tabs.list.find((y) => y.id === f.tab);
  if (!t) return;
  if (t.s.path !== at) t.s.path = at;
  const name = String(title ?? '')
    .trim()
    .slice(0, 200);
  if (name && t.name !== name) t.name = name;
}
/** An extension calls a function of `browser`. The answer, or what went wrong, goes back with the same number. */
async function called(x, w, f, { call, args, id }) {
  const reply = (r) => {
    if (frames.has(w)) send(w, { wikimanitas: x.page.slot, reply: id, ...r });
  };
  try {
    if (!Object.hasOwn(API, call)) throw new Error(`WikiManitas does not have ${call}`);
    if (call.startsWith('storage.')) needs(x, 'storage');
    if (starting.has(w)) await starting.get(w);
    const value = await API[call](x, args ?? [], f, w);
    reply({ value: plain(value) });
  } catch (err) {
    reply({ error: String(err?.message ?? err) });
  }
}
/** A message of an extension (web.js). */
function fromExtension(x, w, f, m) {
  if (m.answer) answered(m.answer, w, x.page.slot, m);
  else if (m.port) onPort(x, m, f, w);
  else if (typeof m.at === 'string') located(x, f, m);
  else if (m.over) {
    if (f.kind === 'options') insteadMenu(x, f, m);
  } else if (Array.isArray(m.size)) {
    if (f.view === 'dialog' && shown.page?.popup) shown.page.size = m.size.map((n) => Math.ceil(Number(n) || 0));
  } else if (m.ready) ready(w, f).catch((err) => console.error(err));
  else if (m.call) called(x, w, f, m);
}
addEventListener('message', ({ data: m, source: w }) => {
  if (typeof m?.wikimanitas !== 'number') return;
  const f = frames.get(w) ?? inside(w, m.wikimanitas);
  if (!f) return;
  if (m.press) dispatchEvent(new Event('framepress'));
  else if (m.keys) {
    // The keys of the app itself come first, as elsewhere.
    if (dispatchEvent(new CustomEvent('framekey', { detail: m.keys, cancelable: true }))) shortcut(m.keys);
  } else if (m.wikimanitas === 0) fromPage(w, f, m);
  else {
    // A frame speaks only for its own extensions.
    const x = f.xs.find((y) => y.page.slot === m.wikimanitas);
    if (x) fromExtension(x, w, f, m);
  }
});
