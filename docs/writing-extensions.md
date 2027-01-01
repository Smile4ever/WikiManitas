# Writing an extension

An extension adds buttons and checks to the editor of WikiManitas. You need to know some JavaScript. How to install one is in [the manual](manual/settings.md#extensions), and why it works like this in [the plan](extensions-plan.md).

- [Start with the example](#start-with-the-example)
- [The manifest](#the-manifest)
- [What your code gets and gives](#what-your-code-gets-and-gives)
- [Functions](#functions)
- [Limits](#limits)
- [Extensions for pages](#extensions-for-pages)
- [User scripts](#user-scripts)
- [When something goes wrong](#when-something-goes-wrong)

## Start with the example

[examples/units](../examples/units) has one button and one check, in two languages. Zip the contents of that folder, with `manifest.json` at the top of the zip, and install it. After a change: zip it again and install it again. What your extension stored stays.

The smallest extension has two files. `manifest.json`:

```json
{
  "manifest_version": 3,
  "name": "Units",
  "version": "1.0.0",
  "browser_specific_settings": { "gecko": { "id": "units@example.org" } },
  "background": { "scripts": ["background.js"] },
  "wikimanitas": {
    "api": 1,
    "permissions": ["page.read", "page.propose"],
    "commands": [{ "id": "space", "title": "Space before units" }]
  }
}
```

`background.js`:

```js
wikimanitas.commands.onRun.addListener(async ({ command, page }) => {
  const text = page.text.replace(/(\d)(km|kg)\b/g, "$1 $2");
  if (text === page.text) return { message: "Nothing to change." };
  return { text, summary: "space before unit" };
});
```

The layout is that of a browser extension, Manifest V3. An extension for a browser that works on pages is something else: see [Extensions for pages](#extensions-for-pages).

## The manifest

| Key | |
|---|---|
| `manifest_version` | must be 3 |
| `name`, `version`, `description`, `author` | `__MSG_name__` takes the text from `_locales` |
| `browser_specific_settings.gecko.id` | needed. Letters, digits and `-._@`, at most 80. The same id replaces the version that is installed |
| `background.scripts` | the files to run, in order; `background.service_worker` with one file works too |
| `default_locale` | the language to use when `_locales` does not have that of the app |
| `permissions` | only `storage` |
| `wikimanitas.api` | must be 1 |
| `wikimanitas.permissions` | `page.read`: the text and the title of the page. `page.propose`: giving back a new text |
| `wikimanitas.commands` | at most 10 buttons, each with an `id` and a `title` |
| `wikimanitas.checks` | at most 5 checks, each with an `id` and a `title` |

Any other permission, and `content_scripts`, `web_accessible_resources`, `externally_connectable` and `declarative_net_request`, stop the installation. Other keys do nothing, and the screen for installing names them.

## What your code gets and gives

Your scripts start again for every question: a variable does not keep its value, so use `storage.local`. Each event has one listener, which may be `async`.

| Event | Gets | Gives back |
|---|---|---|
| `wikimanitas.commands.onRun` | `{ command, page }` | an object with any of `text` or `replace`, `summary` and `message`, or nothing |
| `wikimanitas.checks.onRun` | `{ check, page }` | a list of `{ message, start, end, fix }`, or nothing |

- `command` and `check` are the `id` from the manifest.
- `page` is `{ wiki, title, text, selection: { start, end, text } }`; `wiki` is an address such as `nl.wikipedia.org`. Without `page.read` there is only `selection`. For a check the selection is empty.
- `text` is the whole new text. `replace` comes in the place of what was selected. The user sees the difference before publishing, and Ctrl+Z undoes it.
- `summary` goes in the edit summary, unless the user wrote one. Write it in the language of the wiki, which can differ from the language of the app.
- `start` and `end` are places in `page.text`, counted as JavaScript does. `fix` is optional: a better text for that place, behind the button "Apply".

A check runs while "Check text" is open, shortly after the user stops typing.

## Functions

`browser` and `chrome` are the same.

| Function | |
|---|---|
| `browser.storage.local.get`, `.set`, `.remove`, `.clear` | needs the permission `storage`; at most 1 MB. Nothing is kept from a run that fails |
| `browser.i18n.getMessage`, `.getUILanguage` | texts from `_locales/<language>/messages.json` |
| `browser.runtime.id`, `.getManifest` | |
| `wikimanitas.version` | `{ app, api }` |
| `console.log`, `.info`, `.debug`, `.warn`, `.error` | see [below](#when-something-goes-wrong) |

There is no internet, no timer, no DOM and no `URL`. A library works if it needs none of those.

## Limits

| What | Limit |
|---|---|
| a command | 10 seconds |
| a check | 2 seconds |
| memory | 64 MB, with a stack of 512 KB |
| text it gives back | 2 MB |
| remarks from one check | 200 |
| package | 5 MB zipped, 20 MB unpacked, 500 files |

An extension that fails three times in a row is switched off. The user can switch it on again.

## Extensions for pages

The id may also be one in braces, such as `{7c53a467-2542-497a-86fb-59c2904a56d1}`. When it is only in the signature of Mozilla, the app takes it from there.

An extension without the key `wikimanitas` is one for a browser. It works in the previews of the app, and needs `content_scripts`, a button (`action`) or a menu (`contextMenus` with a `background`). Manifest V3 is best; V2 works too, with `browser_action` and `applications`.

| | |
|---|---|
| `runtime` | `sendMessage`, `onMessage`, `connect`, `onConnect`, `onInstalled`, `onStartup`, `getURL`, `getManifest`, `openOptionsPage`, `getPlatformInfo`, `getBrowserInfo`, `lastError`, `id` |
| `storage` | `local`, `sync` (also only on this computer), `session` (until the app closes), `managed` (always empty) and `onChanged` |
| `tabs` | `query`, `get`, `getCurrent`, `create`, `move`, `duplicate`, `reload`, `remove`, `sendMessage`, `connect`; `onCreated`, `onUpdated`, `onActivated`, `onRemoved`. `update` with an address opens a new tab. A tab that opened in the browser can be asked for again with `get`, but the app cannot see or close it. A page of the extension opens in a tab of the app. `captureVisibleTab` only works on Windows. Pinning, muting and `discard` do nothing. A page is always at 100%: `getZoom` gives 1. `detectLanguage` gives the language of the wiki |
| `scripting` | `executeScript` with `files` or `func` and `args`, `insertCSS`, `removeCSS`, and `registerContentScripts` with what belongs to it. Wait for `tabs.onUpdated` with `status: "complete"` |
| `action` | the button at the top of the app: `onClicked` or a popup, `setTitle`, `setIcon`, `setBadgeText`, `setBadgeBackgroundColor`, `setPopup`, `enable`, `disable`, `openPopup` and what reads these |
| `sidebarAction` | a panel beside the page, from `sidebar_action` in the manifest, or `side_panel` as in Chrome (then `sidePanel` is there too): `open`, `close`, `toggle`, `isOpen`, `setPanel`, `setTitle`, `setIcon`. There is one panel at a time, and none in a narrow window |
| `contextMenus`, `menus` | `create`, `update`, `remove`, `removeAll`, `refresh`, `overrideContext`, `getTargetElement`, `onClicked`, `onShown`, `onHidden`. In a preview for `page`, `link`, `image`, `video`, `audio`, `editable` and `selection`; also for `tab` and `action`, and `all`. A submenu becomes one line: "Search › Images". The icon of the extension is in front of each item; pictures of items themselves (`icons`) do not show. An item with `enabled: false` is left out, and not shown in grey |
| `userScripts` | `register`, `getScripts`, `update`, `unregister`, `execute` and `configureWorld`, with `runtime.onUserScriptMessage`. All scripts of an extension share one world, with only `runtime.sendMessage` in it. The permission counts from the installation, also when it is in `optional_permissions` |
| `alarms` | everything. They stop when the app closes |
| `windows` | there is one window: `get`, `getCurrent`, `getAll`, `getLastFocused`. `create` opens the browser; `update` does nothing |
| `notifications` | `create` shows the text in the status line. Nobody can click on it |
| `i18n` | `getMessage`, `getUILanguage`, `getAcceptLanguages`, `detectLanguage` (by the letters only: a text in Latin letters counts as the language of the page) |
| `permissions` | `contains`, `getAll`; `request` only says whether it was given at installation |
| `commands` | `onCommand` and `getAll`, with the `suggested_key` from the manifest, also `_execute_action` and `_execute_sidebar_action`. A shortcut of the app itself goes first, and the user cannot change one |
| `cookies` | `get`, `getAll`, `set`, `remove`, `onChanged`: only the cookies that this extension got itself or in its login window, and never those of a wiki. See [Logging in](#logging-in-at-a-website) |
| `sessions` | `getRecentlyClosed`, `restore`: tabs of the app |
| `search` | `search`, `query`: in the browser. `get` gives an empty list |
| `theme` | `getCurrent` gives no colours, as with the default theme of Firefox; use `prefers-color-scheme` for light and dark. `onUpdated` never comes |
| `webNavigation` | the events, for previews and pages of the extension |
| `contextualIdentities`, `browserSettings` | are there, but there are no containers and nothing can be set |
| `webRequest`, `declarativeNetRequest`, `omnibox` | are there, but nothing happens: no event comes and no rule counts |
| `bookmarks`, `downloads` | give an error |

Every function gives a promise, or takes a callback as in Chrome.

- **The catalog** in the settings shows only the extensions in the lists `KNOWN` and `SCRIPTS` in `src-tauri/src/extensions/catalog.rs`. Try one before you add it there. The rest comes from addons.mozilla.org and greasyfork.org.
- **Permissions:** `storage`, `tabs`, `scripting`, `userScripts`, `alarms`, `notifications`, `activeTab`, `contextMenus` (or `menus`), `menus.overrideContext`, `clipboardWrite`, `cookies`, `search`, `sessions`, `theme` and `webNavigation`. With `bookmarks`, `downloads`, `clipboardRead`, `unlimitedStorage`, `webRequest`, `webRequestBlocking`, `declarativeNetRequest`, `sidePanel`, `browserSettings` and `contextualIdentities` it can be installed, but they do nothing or little: see the table. Any other one stops the installation, such as `history` or `nativeMessaging`. Permissions in `optional_permissions` are never given, except `userScripts`. `activeTab` counts for the preview in view, also without a click.
- **Content scripts:** `matches`, `exclude_matches`, `include_globs`, `exclude_globs`, `js` and `css`. Each file is loaded by itself, in the order of the manifest. All of them on one page share one world, with the functions and variables that they make at their top level. As in Firefox, those are not a part of `window`. `globalThis`, and older ways to ask for it such as `(function () { return this; })()`, give that world. `wrappedJSObject` is what the page itself has, and `cloneInto` and `exportFunction` are there. An address in `css` files is relative to the extension.
- **The background** is a page with `scripts`, also as modules, or a `page` of its own. A `service_worker` works when it does not use `importScripts` or `self.clients`.
- **Manifest V2:** `tabs.executeScript` runs a `file` or `code`, but gives no result back.
- **A list of tabs:** when an extension has a panel and one of its scripts has `tabs.onMoved`, the app hides its own tabs while `default_panel` is open.
- **The page** is the preview of an article. See [below](#outside-previews) for other screens. `location`, `document.location` and `document.URL` are its address on the wiki. `document_start` and `all_frames` make no difference.
- **Internet:** `fetch` and `XMLHttpRequest` (only asynchronous) work for the addresses in `host_permissions`, which the user sees before installing; an address in `content_scripts` is not enough. The path in such an address does not count, as in browsers. Websites of Wikimedia do not have to be in the manifest: see [below](#extensions-for-wikipedia). Never with a login of the browser, and not in the local network. With the permission `cookies` and `credentials: "include"`, the cookies of the extension itself go along. An answer is at most 20 MB. On a wiki, only `GET` and `HEAD`: publishing goes through the app. Pictures and scripts from elsewhere do not load by themselves. The background always stays loaded.
- **Layout:** `browser_style` in `sidebar_action` and `options_ui` gives a page the margins and sizes of Firefox. In Manifest V2 it is on by default. In SVG files, `context-fill` and `context-stroke` become a grey that suits light and dark.
- **Closed off:** all scripts run in frames with a sandbox. The pages of an extension have an origin of their own, so `localStorage` and `indexedDB` work there; they go when the extension is removed, and are not in a backup. Previews have another origin, the same for all of them. The app itself is out of reach. Extensions on the same page share its document, and can get in each other's way.
- **`window.top`** in a script file of a page of an extension is that page itself, as in a browser, although it is in a frame of the app. It has to be written like that: `top` alone, or a script in the HTML, still gives the app.
- **A frame in the page:** a content script can add a frame with a page of its own extension, when that is in `web_accessible_resources`.

### Outside previews

An extension works in previews, and its items of `contextMenus` also in text fields. A user script works on the changes of the watchlist too. Other screens of the app are off until the user ticks "Also on other screens of the app".

- **On other screens of the app**, the content scripts run in a frame that is not in view, with an empty page. Its address is `https://<wiki>/wiki/Special:BlankPage/WikiManitas`, so `matches` has to fit that. Each tab has a frame of its own, and `tabs.query` and `window.close` work as in a preview.
- **What arrives there:** `mousedown`, `mouseup`, `click`, `auxclick`, `dblclick`, `keydown` and `keyup`. The target is `body`, or an `a` or `img` with the address of the link or picture that was under the mouse. `isTrusted` is false. Clicks on buttons and in fields do not arrive, nor do keys in a field and keys that the app uses itself.
- **What works there:** `window.scrollBy` and `window.scrollTo` scroll what the user sees. `scrollHeight` and `scrollWidth` of `document.documentElement` are those of what scrolls. `preventDefault` does nothing, and nothing that a script adds to the page is in view. `scripting.executeScript`, `insertCSS` and `captureVisibleTab` need a preview.
- **Messages:** when a tab has a preview too, `tabs.sendMessage` gives the answer of the preview.
- **The menu:** items of `contextMenus` appear on other screens for `page`, `link`, `image` and `selection`, and in fields for `editable`, `selection` and `link`. `onClicked` gets `selectionText` there; `onShown` does not.

### Extensions for Wikipedia

| What it expects | What is there |
|---|---|
| parts of the page | the title (`#firstHeading`), `#siteSub`, `#contentSub`, `#mw-content-text`, the tools (`#p-tb`), `#p-views` with `#ca-edit` and `#ca-history`, `#p-namespaces`, `#p-personal` and `#p-cactions`, and the usual classes on `body`. The user only sees the title and the menus when a script adds something to them. There are no names in the menus, no list of languages and no search field |
| `mw` | the loader of MediaWiki itself, from the wiki of the page. It is there before the content scripts when a script of the extension has `mw.config`, `mw.loader`, `mw.hook`, `mw.util`, `mw.Api` or `mw.msg` in it. `mw.loader.using` loads other modules, and `mw.config` has the names and numbers of the page. The user is never logged in |
| a script in the page | a `script` element with an address from `runtime.getURL`, or with a text in it, works when a script of the extension makes it. Scripts from other websites do not load, and neither do gadgets |
| the websites of Wikimedia | anybody may read from these, so extensions often leave them out of the manifest. When `fetch` or `XMLHttpRequest` is in the scripts, those that are named in them count as if they are in `host_permissions`. The list is `WIKIMEDIA` in `src-tauri/src/extensions/web.rs`; the user sees them before installing |

Only reading works: a script cannot publish, also not with `mw.Api`.

### Logging in at a website

With the permission `cookies`, `tabs.create` with an address in `host_permissions` opens in a window of WikiManitas instead of the browser, once the extension has used the cookies of that website (with `browser.cookies` or `fetch`). The user logs in on the website itself, and the extension gets the cookies of the websites in its `host_permissions`. Each extension has a window with a profile of its own, so it never sees the login of another one. Scripts of the extension do not run in that window. The app keeps the cookies that have an end date in the keychain.

## User scripts

A file with `// ==UserScript==` at the top, such as [Firepatrol](https://greasyfork.org/scripts/8135), becomes an [extension for pages](#extensions-for-pages) with one script. It keeps its place when the `@name` and `@namespace` stay the same.

| In the header | |
|---|---|
| `@match`, `@include` | at least one. An address such as `https://*.wikipedia.org/*`; regular expressions do not work |
| `@exclude`, `@exclude-match` | |
| `@grant` | `none`, `window.close`, `GM_info`, `GM_notification`, `GM_addStyle`, `GM_openInTab`, `GM_getValue`, `GM_setValue`, `GM_deleteValue`, `GM_listValues`, `GM_setClipboard`, `GM_registerMenuCommand`, `GM_unregisterMenuCommand`, `GM_xmlhttpRequest`, `GM_getResourceText`, `GM_getResourceURL` and `GM_log`, and these with a dot: `GM.notification`. Also `unsafeWindow`, but the scripts of the wiki do not run in a preview. `GM_registerMenuCommand` adds something to the menu of a right-click |
| `@name`, `@version`, `@description`, `@author`, `@icon` | the icon only as a `data:` address in base64 |
| `@connect` | the websites for `GM_xmlhttpRequest`. Without it that is every website |
| `@require`, `@resource` | only `https`. The app fetches these files once, when you install the script, and shows which websites they come from. A hash behind the address, such as `#sha256=...`, is checked |
| any other `@grant` | stops the installation |

On a change of the watchlist, a script runs on a page that is not in view. Its address is that of the change, `.../w/index.php?title=...&diff=...&oldid=...`. The keys that the user presses on the watchlist arrive there, except those the app uses itself. There is no text of the article, only the buttons of the wiki:

| Element | When | A click |
|---|---|---|
| `.patrollink a` | the change is not patrolled yet | marks it as patrolled and goes to the next one |
| `#differences-nextlink` | there is a next change | goes there; so does giving its address to `location` |
| `.mw-thanks-thank-link` | you did not thank for this edit yet | the first does nothing, the second thanks, as on the wiki |

A click only counts within ten seconds after a key, and once for each key. `window.close()` closes the tab of a preview, and does nothing on the watchlist.

## When something goes wrong

*Settings*, *Extensions* shows what your extension wrote the last time with `console`, and the errors with their line numbers.

| Message | Usually |
|---|---|
| "... gave an answer that WikiManitas does not understand." | there is no listener for the event, a place is outside the text, or `page.propose` is missing in the manifest |
| "... took too long and was stopped." | a loop without an end, or a regular expression that tries too many ways |
| "... failed: ..." | an error in your code; the rest of the line is its message |
