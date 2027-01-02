# Extensions: choices and plans

Why extensions work the way they do, and what may still come. What an extension can use, with every key, function and limit, is in [writing-extensions.md](writing-extensions.md). How to install one is in [the manual](manual/settings.md#extensions).

- [In short](#in-short)
- [Two kinds](#two-kinds)
- [Extensions for the editor](#extensions-for-the-editor)
- [Extensions for pages](#extensions-for-pages)
- [The package and the catalog](#the-package-and-the-catalog)
- [Safety](#safety)
- [What may come](#what-may-come)
- [Open questions](#open-questions)

## In short

- An extension proposes, and you decide. It can never publish a text, and never gets your login at a wiki.
- It uses the file layout and the names of WebExtensions, so whoever wrote one for Firefox or Chrome feels at home.
- Its code never runs in the window of the app itself, where it could press every button for you.
- You see what it may do before you install it. The app never says that an extension is safe.
- Extensions only work on computers, not on Android.

## Two kinds

The key `wikimanitas` in the manifest decides which kind it is.

| | For the editor | For pages |
|---|---|---|
| Made for | WikiManitas | a browser, or a user script |
| Works on | the wikitext | the preview of a page, and other places if you allow it |
| Gives | a new text, a message or remarks | whatever it does in the page, a button, a menu, a panel |
| Runs in | an engine without a document, in a process of its own | frames with a sandbox |
| Runs when | the app asks it something | the page is open; its background always |
| Internet | none | only the addresses you see before installing |
| Manifest | V3 | V3 or V2 |

There are two because neither place suits both. An engine without a way out is the easiest to understand and to test, but scripts for pages need a document.

**Not the extensions of the webview.** Tauri can load browser extensions, but differently on every system: Windows takes Chrome extensions, Linux takes compiled libraries, and macOS and Android have nothing. They would also run inside the window of the app.

## Extensions for the editor

```
 Toolbar.svelte          ──► extension_run   ─┐
 ExtensionRemarks.svelte ──► extension_check ─┴► mod.rs ──► host.rs ──► engine.rs, in a process of its own
        ▲                                         │ checks permissions, limits and the answer
        └──────── a proposal or remarks ◄─────────┘
```

- **The engine is QuickJS**, from the crate `rquickjs`. It limits memory, stack and time. `prelude.js` makes the functions that an extension sees.
- **A process of its own**, because the engine cannot stop everything in time: a loop around a slow built-in function, such as `for (;;) text.split("")`, goes on. The app can always end a process. A mistake in the engine also cannot reach the memory of the app.
- **One question in, one answer out**, as JSON. What the extension stored goes along with the question and comes back with the answer, so there are no messages in between.
- **A new engine for every run.** Nothing leaks from one page to the next. What must last goes in `storage.local`, and is only kept when the run succeeds.
- **One listener for each event**, because two answers would leave the app guessing.
- **No screen of its own.** The app shows the buttons, the messages and the remarks. A proposal comes in the text field, and you see the difference before you publish.

`wikimanitas.api` is one number, now 1. A new function or a new optional field does not change it; removing something or giving it another meaning does. From number 2 on, the app should also support the number before it. An extension for a number that the app does not support stays installed, with a message that says why it does not run.

## Extensions for pages

- **Every document has an address of its own**, with the scheme `wmext`, served by `web.rs`. The address of an extension has a number made from its id, so what it keeps in the webview never goes to another extension.
- **The frame has a sandbox and a strict policy.** It is another origin than the app, has no direct way to the internet, and the commands of Tauri do not listen to it.
- **All requests are messages** to `src/webext.svelte.js`, which decides. `web.js` turns those into the functions of `browser`.
- **The app does the requests to the internet**, so that it can check the address, also after every redirect. On a wiki only `GET` and `HEAD` work, because an edit without your account would still be public.
- **Cookies are separate.** An extension with the permission `cookies` has cookies of its own, filled in a login window with a profile of its own. Cookies of a wiki never get into them.
- **What a browser has and the app does not** is refused at installation, such as `history`, unless the rest of the extension is still useful. Then the function is there and does nothing, or gives an error.
- **Without such an extension, a preview has no scripts at all.**
- **A user script** becomes an extension for pages with one script. On the watchlist it can press the buttons to patrol and to thank, which are public, but only shortly after you pressed a key, and once for each key.

### Outside previews

Every extension works in previews and in the menu of text fields, and a user script on the changes of the watchlist. Other screens of the app are the only choice; it is in the column `places` of the table `extension`.

- **A screen of the app never has a script of an extension in it**, because such a script could publish. `ExtensionScreen.svelte` has a frame of the same kind as a preview, which is empty and not in view, and tells it about clicks and keys. All an extension can do with those is what it could do already, such as closing a tab, and scrolling.
- **Nothing of an extension is drawn over the app.** It could put "Cancel" over a button that publishes. So extensions that show something in the page only work in previews.
- **Fields only have the menu.** What you type does not go to an extension, and it gets the selected text when you choose its item, not when the menu opens.
- **Other screens are off at first**, because what you read before you installed it only spoke of previews.
- **One choice and one sentence.** There were four places to tick, and a long list of permissions. People did not read that. So the screen first says where the text of a page can go, and the rest is behind "What else it may do".

### Scripts from a wiki account

- **What you choose becomes one extension**, `wiki-account@wikimanitas`, so it has the limits of every extension for pages: no login, and only reading from a wiki. It does not work on the watchlist.
- **They are always updated by themselves**, also when they do more than before. That is what happens on the wiki too, and they cannot get more rights here: those are fixed in `wikiscripts.rs`.
- **The app reads the page to find what it loads** and does not run it for that. So it does not find a name that is put together by code.
- **A template on top of a page goes through the editor.** When a script follows an address for editing with a template as `preload`, such as `Nuweg|Reason`, the app opens that page with the template as a draft (`templatelink.js`). You see the difference and publish it, so the script itself still cannot edit.
- **No window with the wiki itself**, where such scripts could edit: that would go around looking at the difference and around test mode.

## The package and the catalog

- **The package stays one file in the database** and is only read in memory. Nothing is unpacked on the disk, so no name in it can end up elsewhere.
- **Installing takes exactly what you saw.** The app keeps the package in memory while you read what it may do.
- **Only what asks for nothing more is updated by itself.** Once a day `extension_updates` in `catalog.rs` looks for newer versions of what is in the catalog, and only installs one that `asks_more` finds nothing new in: no other permission, website or downloaded file. Anything else waits, and shows the whole list of permissions again before it is installed. An extension from a file that is not in the catalog is never updated. What the extension stored stays.
- **The catalog is a fixed list** in `catalog.rs`, with only extensions that were tried here. Names, pictures and files come from addons.mozilla.org and greasyfork.org. For files from Mozilla the hash is checked.
- **Signatures are not checked.** Signing without somebody who reviews the code would only look safe. The app says that it does not check who made an extension from a file.

## Safety

What we protect: your account, your texts and drafts, your computer, and the wiki. Who we expect: somebody who writes a bad extension on purpose, a good extension that was taken over, and a wiki page made to mislead an extension.

| Danger | What stops it |
|---|---|
| publishes something in your name | there is no function for it, requests to a wiki can only read, and it never gets the cookies of a wiki |
| calls a command of the app | the engine does not know Tauri, and Tauri does not listen to the frames |
| sends your text away | the engine has no internet. An extension for pages only reaches the addresses that you saw. **It can send the text of the page there**, and the installation screen says so |
| listens to what you do in the app | only where you allow it. It never gets the keys you press in a field, the text on the screen or a password |
| reaches your own network | the app only sends requests to public addresses, and checks that again after every redirect |
| hangs or eats memory in the engine | limits on time, memory and size, and the app ends the process. After three failures in a row, the extension is switched off |
| a package that is far larger than it seems | the size is counted while unpacking |
| gets more rights with an update | such an update is not installed without you, and you see all permissions again |
| a good extension that was taken over sends an update | it cannot get more rights by itself, but it can misuse those it had. Mozilla reviews what is on its site; you can switch updating off |
| puts HTML in its name or a message | the app shows it as one line of text, never as HTML |
| comes along with a task or a backup | an imported task never installs an extension or switches one on. When a backup may come from somebody else, its extensions are switched off |

What stays risky:

- a proposal that looks right and is wrong;
- a mistake in QuickJS or in the webview;
- extensions for pages on the same preview share its document, and can get in each other's way;
- an extension for pages has no limit on time or memory.

The unit tests in `src-tauri/src/extensions/` try hostile scripts, packages and answers. The screen tests `extensions`, `userscript` and `pages_extension` in `test/screens/extensions.py` try the whole way, also whether a script in a page can reach the app.

## What may come

Nothing here is promised. Each part needs a real extension that asks for it.

| What | How |
|---|---|
| Internet for the editor | `wikimanitas.net.fetch`, only for the addresses in `host_permissions`, without cookies or a login, with the checks that extensions for pages have. The answer has to come while the extension runs, so this needs messages between the app and the engine, and a longer limit |
| A step in *Tasks* | an extension as a part of "Edits", as "Program" is now: it gives a new text, or "skip" with a reason. It does not count for "Save automatically" at first |
| A form for settings | `wikimanitas.settings`: a list of `{ id, title, type, default }`, where `type` is `text`, `number`, `boolean` or `choice`. The app draws it |
| `runtime.onInstalled` for the editor | a listener can be added already, but the app never calls it |
| Loading a folder | for whoever writes an extension: read again at every run, without zipping |
| Starting without extensions | a way to open the app when one gives trouble |
| Android | the engine needs another way there, because it now runs as a process of its own |

## Open questions

- Which extensions for the editor do people want? "Program" and find and replace already do much of this.
- Should an update point out which permissions are new, instead of only showing the whole list?
- Do extensions for pages need a limit on time or memory, and can the webview give one?
