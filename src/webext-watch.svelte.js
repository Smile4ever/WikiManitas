// Tells extensions what happens to the tabs and the window of the app.
import { untrack } from 'svelte';
import { has, withBackground } from './webext-where.js';
import { tell } from './webext-frames.js';
import { accessed, seen, tabIcon, urlOf } from './webext-tabs.js';
import { tabs } from './tabs.svelte.js';
import { buttons } from './webext-buttons.svelte.js';

// A click in a frame takes the focus from this document, but not from the window.
let focused = true;
const focus = () =>
  setTimeout(() => {
    if (focused === document.hasFocus()) return;
    focused = !focused;
    for (const x of withBackground()) if (has(x, 'tabs')) tell(x, 'windows.onFocusChanged', [focused ? 1 : -1]);
  }, 50);
addEventListener('focus', focus);
addEventListener('blur', focus);
/** A page is there: what an extension hears about that, in the order of a browser. */
export function arrived(x, t) {
  const tab = seen(x, t),
    url = tab.url,
    about = { tabId: t.id, frameId: 0, parentFrameId: -1, url: url ?? '', timeStamp: Date.now() };
  tell(x, 'tabs.onUpdated', [t.id, { status: 'loading', ...(url && { url }) }, { ...tab, status: 'loading' }]);
  const steps = has(x, 'webNavigation') ? ['onBeforeNavigate', 'onCommitted', 'onDOMContentLoaded', 'onCompleted'] : [];
  for (const n of steps) tell(x, `webNavigation.${n}`, [about]);
  tell(x, 'tabs.onUpdated', [t.id, { status: 'complete' }, tab]);
}
/** The tab that went to another place, when the tabs are still the same ones: { id, fromIndex, toIndex }. */
function moved(was, now) {
  if (was.length !== now.length || was.every((id, n) => id === now[n])) return null;
  const rest = (list, id) => String(list.filter((y) => y !== id)),
    id = now.find((y) => rest(was, y) === rest(now, y));
  return id === undefined || !was.includes(id) ? null : { id, fromIndex: was.indexOf(id), toIndex: now.indexOf(id) };
}
// The tabs as they were, to tell extensions what changed.
let before = new Map(),
  was = 0;
$effect.root(() => {
  $effect(() => {
    const now = new Map(tabs.list.map((t) => [t.id, { name: t.name, url: urlOf(t), icon: tabIcon(t) }])),
      on = tabs.active;
    untrack(() => {
      /** @type {[string, (x: any) => any[]][]} */
      const news = [];
      for (const id of before.keys())
        if (!now.has(id)) {
          news.push(['tabs.onRemoved', () => [id, { windowId: 1, isWindowClosing: false }]]);
          for (const b of Object.values(buttons)) delete b.tabs[id];
        }
      for (const [id, t] of now) {
        const old = before.get(id),
          tab = (x) =>
            seen(
              x,
              tabs.list.find((y) => y.id === id),
            );
        if (!old) news.push(['tabs.onCreated', (x) => [tab(x)]]);
        else if (old.name !== t.name || old.url !== t.url || old.icon !== t.icon)
          news.push([
            'tabs.onUpdated',
            (x) => {
              const s = tab(x);
              return [
                id,
                {
                  ...(old.name !== t.name && s.title !== undefined && { title: s.title }),
                  ...(old.url !== t.url && s.url !== undefined && { url: s.url }),
                  ...(old.icon !== t.icon && s.favIconUrl !== undefined && { favIconUrl: s.favIconUrl }),
                },
                s,
              ];
            },
          ]);
      }
      const order = moved([...before.keys()], [...now.keys()]);
      if (order)
        news.push([
          'tabs.onMoved',
          () => [order.id, { windowId: 1, fromIndex: order.fromIndex, toIndex: order.toIndex }],
        ]);
      if (on !== was) {
        accessed.set(was, Date.now());
        accessed.set(on, Date.now());
        const previousTabId = was;
        news.push(['tabs.onActivated', () => [{ tabId: on, windowId: 1, previousTabId }]]);
      }
      // The first time there is nothing to compare with.
      if (before.size) for (const x of withBackground()) for (const [event, args] of news) tell(x, event, args(x));
      before = now;
      was = on;
    });
  });
});
