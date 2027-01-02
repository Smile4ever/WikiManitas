// The frames with scripts and pages of extensions, and the messages to them.

// The frames that may send messages: window -> { kind, xs, tab, url, element, ready, queue }. A frame speaks only for its own extensions.
// A page of an extension also has a view: 'dialog', 'tab', 'sidebar', or 'inside' when it is in a frame of another page.
// `live` has the extensions that have a script in a page. Only those can answer.
// The frame of a change also has act(what), and quiet() for when the app itself says what happens.
// The frame that stands for a screen of the app has scroll(how). It is never in view, and not a page in which an extension can do something later.
export const frames = new Map();
export const send = (w, m) => w.postMessage(m, '*');
/** Does something as soon as the scripts of a frame are there. */
export const later = (f, go) => {
  if (f.ready) go();
  else f.queue.push(go);
};
function sendIn(element, m) {
  const w = element.contentWindow,
    f = frames.get(w);
  if (f) later(f, () => send(w, { wikimanitas: 0, ...m }));
}
/** Gives a key to the scripts in a frame. */
export const pressIn = (element, { key, code, shiftKey }) => sendIn(element, { key: { key, code, shiftKey } });
/** Gives them something that happened on a screen of the app. Not when the frame only starts long after it: then a key would still close a tab while you do something else. */
export function echoIn(element, echo) {
  const w = element?.contentWindow,
    f = frames.get(w),
    since = performance.now();
  if (f)
    later(f, () => {
      if (performance.now() - since < 1500) send(w, { wikimanitas: 0, echo });
    });
}
export const GONE = 'Could not establish connection. Receiving end does not exist.';
/** The frames of an extension, except the one that asks. */
export const others = (x, kinds, not) =>
  [...frames]
    .filter(([w, f]) => !(f.host && w.closed && frames.delete(w)))
    .filter(([w, f]) => w !== not && kinds.includes(f.kind) && f.live.has(x.id));
/** The frames with scripts of an extension in a tab: [those that count, the rest]. A preview knows more about the page than the frame that stands for the screen around it. */
export const inTab = (x, id, not) => {
  const all = others(x, ['content'], not).filter(([, f]) => f.tab === id),
    pages = all.filter(([, f]) => !f.scroll);
  return pages.length ? [pages, all.filter(([, f]) => f.scroll)] : [all, []];
};
// Answers from listeners that are still to come.
export const answers = new Map();
let last = 0;
/** Keeps { good, bad, to, slot } until the window `to` answers. Gives the number that goes along with the question. */
export const expectAnswer = (answer) => {
  const id = ++last;
  answers.set(id, answer);
  return id;
};
/** An answer came in. Only the window that was asked can give it. */
export function answered(id, w, slot, { value, error }) {
  const a = answers.get(id);
  if (!a || a.to !== w || a.slot !== slot) return;
  answers.delete(id);
  if (error === undefined) a.good(value);
  else a.bad(String(error));
}
/** Sends a message to the listeners of an extension. The first answer counts. */
export function deliver(x, list, message, sender, user) {
  if (!list.length) return Promise.reject(GONE);
  return Promise.any(
    list.map(
      ([w, f]) =>
        new Promise((good, bad) => {
          const id = expectAnswer({ good, bad, to: w, slot: x.page.slot });
          // The scripts of the background may still be loading.
          later(f, () => send(w, { wikimanitas: x.page.slot, deliver: id, message, sender, user }));
        }),
    ),
  ).catch((e) => {
    throw e.errors?.[0] ?? e;
  });
}
/** Tells parts of an extension that something happened. */
export const tell = (x, event, args, kinds = ['background', 'options']) => {
  for (const [w, f] of others(x, kinds))
    later(f, () => send(w, { wikimanitas: x.page.slot, event, args: plain(args) }));
};
// A copy: what is in the state of the app cannot be sent as it is.
export const plain = (v) => (v === undefined ? undefined : JSON.parse(JSON.stringify(v)));
