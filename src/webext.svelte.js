// Extensions for pages. Their scripts run in frames that cannot reach the app: see src-tauri/src/extensions/web.rs.
// What they can ask for is in "Extensions for pages" in docs/writing-extensions.md.
//
// The screens import everything from this file. The work is in the files next to it, in the order in which they build on each other:
//   webext-where.js            which extensions there are, what each may do, and on which pages its scripts belong
//   webext-frames.js           the frames with their scripts and pages, and the messages to them
//   webext-tabs.js             the tabs of the app, as an extension sees them
//   webext-storage.js, webext-alarms.js, webext-ports.js, webext-network.js, webext-mediawiki.js
//   webext-panels.svelte.js, webext-buttons.svelte.js, webext-menus.js      what you see of an extension
//   webext-scripts.js, webext-open.js                                       putting scripts in a page; opening tabs
//   webext-watch.svelte.js     tells extensions what happens to the tabs
//   webext-api.js              the list of every function that an extension can call
//   webext-attach.svelte.js    puts extensions in a frame, and starts them
//   webext-messages.js         receives every message of an extension: begin here to follow one
import { closetab, tabs } from './tabs.svelte.js';
import { buttons } from './webext-buttons.svelte.js';
import { listed } from './webext-menus.js';
import { siteTabs } from './webext-open.js';
import { setSidebar, sidebar } from './webext-panels.svelte.js';
import { stored } from './webext-storage.js';
import { address } from './webext-where.js';
import './webext-messages.js';

export { frame, scripted } from './webext-attach.svelte.js';
export { actions, press, shortcut } from './webext-buttons.svelte.js';
export { echoIn, pressIn } from './webext-frames.js';
export { buttonMenu, menuClosed, screenMenu, tabMenu } from './webext-menus.js';
export { openPanel, showOptions, shown, sidebar, tabsInPanel } from './webext-panels.svelte.js';
export {
  diffPage,
  diffUrl,
  forScreens,
  frameKey,
  onlyWikis,
  onPages,
  pageAddress,
  pageUrl,
  SCREEN,
  screenScripts,
  scriptsFor,
  SHELL,
  withBackground,
} from './webext-where.js';

/** After removing an extension: what it left behind goes too. */
export async function forget({ id, page }) {
  stored.delete(id);
  delete buttons[id];
  delete listed[id];
  delete sidebar.set[id];
  siteTabs.delete(id);
  if (sidebar.id === id) setSidebar(null, false);
  if (!page) return;
  for (const t of tabs.list.filter((y) => y.kind === 'extension' && y.s.id === id)) closetab(t.id);
  // What its pages kept in the webview can only be removed from its own address.
  const host = `x${page.slot}`,
    e = document.createElement('iframe'),
    stop = new AbortController();
  await new Promise((done) => {
    addEventListener(
      'message',
      (m) => {
        if (m.source === e.contentWindow && m.data?.wikimanitasCleared) done();
      },
      { signal: stop.signal },
    );
    setTimeout(done, 3000);
    Object.assign(e, { hidden: true, src: address(host, '_clear.html') });
    e.setAttribute('sandbox', 'allow-scripts allow-same-origin');
    document.body.append(e);
  });
  stop.abort();
  e.remove();
}
