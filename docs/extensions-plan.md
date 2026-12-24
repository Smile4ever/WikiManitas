# Plan: extensions in WikiManitas

**Status: the first version is built** (steps 1 to 3 below, for 0.16.0). How to write an extension is in [writing-extensions.md](writing-extensions.md); this page is about the choices behind it, and what may come later. What differs from the first plan:

- **A process of its own from the start.** Trying the engine showed why: it stops ordinary endless loops, memory bombs and slow regular expressions, but not a loop around a slow built-in function, such as `for (;;) text.split("")`. The app can always end a process. One question goes in and one answer comes out, so the messages back and forth described below are not needed.
- **The package stays one file in the database**, and is only read in memory. Nothing is unpacked, so there are no hashes to check either.
- **Left out for now:** the form for settings, `runtime.onInstalled`, loading a folder, the button to start without extensions, icons, Android, and everything in steps 4 and 5.

- [In short](#in-short)
- [What an extension can do](#what-an-extension-can-do)
- [An example](#an-example)
- [The manifest](#the-manifest)
- [The API](#the-api)
- [Limits and errors](#limits-and-errors)
- [How it runs](#how-it-runs)
- [Safety](#safety)
- [Installing and managing](#installing-and-managing)
- [Steps](#steps)
- [Open questions](#open-questions)

## In short

- An extension adds commands and checks to the editor. It gets the wikitext, and gives back a proposal or remarks. You approve, as with everything else.
- It uses the file layout and the names of WebExtensions, Manifest V3. Whoever wrote an extension for Firefox or Chrome feels at home, but **extensions from their stores will not work**: they are about browser tabs and web pages, and WikiManitas has neither.
- The code runs in a small JavaScript engine of its own (QuickJS), started from Rust. It has no window, no files and no internet, except for what this document lists.
- An extension can never save, publish or log in.

### Why not the extensions of the webview?

Tauri can load real browser extensions, but not in the same way on every system: Windows takes Chrome extensions, Linux takes compiled libraries, and macOS and Android have nothing. Such an extension would also run inside the window of the app itself, where it could press every button for you.

### Why not a sandboxed frame?

This was the first idea, and it stays the fallback. A frame shares the webview with the app, so its safety depends on four different webviews all keeping it away from the commands of Tauri. It also needs a wider content security policy for the whole app. An engine that has no way out by itself is easier to understand and to test, and it works the same everywhere. The price: an extension cannot draw its own screen. The app shows its commands, a form for its settings, and its results.

## What an extension can do

| Place | What the extension gives | What you see |
|---|---|---|
| Command in the editor | a new text, or a message | a button under "Extensions"; the new text comes in the ordinary comparison |
| Check in the editor | remarks with a place in the text | in the list of "Check text", with the name of the extension |
| Step in *Bot edits* (later) | a new text, or "skip" with a reason | a part of "Edits", like "Program" is now |

Not possible, on purpose: saving, publishing, moving or deleting pages; accounts, passwords and settings of the app; other tabs, tasks and drafts; files and programs; changing the screen of the app; showing its own window.

## An example

An extension that puts a space between a number and its unit. `manifest.json`:

```json
{
  "manifest_version": 3,
  "name": "Units",
  "version": "1.0.0",
  "description": "Puts a space between a number and its unit",
  "browser_specific_settings": { "gecko": { "id": "units@example.org" } },
  "background": { "scripts": ["background.js"] },
  "permissions": ["storage"],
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

## The manifest

One file, `manifest.json`, of at most 64 KB. Keys that are not in this list are ignored, and the installation screen names them. A key in the third group stops the installation, because the extension would not do what it promises.

| Key | |
|---|---|
| `manifest_version` | must be 3 |
| `name`, `version`, `description` | as in browsers; `__MSG_name__` works |
| `browser_specific_settings.gecko.id` | needed: it names the extension, its storage and its updates. Letters, digits and `-._@`, at most 80 characters |
| `background.scripts` | the files to run, in order. `background.service_worker` with one file works too |
| `default_locale`, `icons`, `author`, `homepage_url` | as in browsers. Icons only PNG |
| `permissions` | only `storage` |
| `host_permissions` | addresses for `wikimanitas.net.fetch`, https only, without a wildcard for the whole host. See [step 4](#steps) |
| `wikimanitas.api` | the version of this API the extension was made for, now 1 |
| `wikimanitas.permissions` | see below |
| `wikimanitas.commands` | at most 10, each with `id`, `title` and perhaps `description` |
| `wikimanitas.checks` | at most 5, with `id` and `title` |
| `wikimanitas.settings` | a form that the app draws: a list of `{ id, title, type, default }`, where `type` is `text`, `number`, `boolean` or `choice` (with `choices`) |

**Refused:** `content_scripts`, `web_accessible_resources`, `externally_connectable`, `declarative_net_request`, and any other permission than `storage`, such as `tabs`, `scripting`, `cookies`, `webRequest` or `nativeMessaging`.

### Permissions

The app shows each one as a sentence before you install.

| Permission | Sentence | Gives |
|---|---|---|
| `page.read` | "Read the page you use it on" | `page.text`, `page.title`, `page.wiki`, `page.selection` |
| `page.propose` | "Propose changes, which you review first" | giving back `text` and `summary` |
| `storage` | "Remember its own settings" | `storage.local` |
| an address in `host_permissions` | "Send data to example.org, possibly including the text of the page" | `wikimanitas.net.fetch` to that address |

Without `page.read`, `page` only has `selection`: what you selected yourself.

## The API

Everything hangs under `wikimanitas`, `browser` and `chrome`. The last two are the same object, and only have the functions below. Every function gives a promise.

### Events

The app calls the extension; never the other way round. An extension that is not asked anything does not run.

| Event | Gets | Gives back |
|---|---|---|
| `wikimanitas.commands.onRun` | `{ command, page, settings }` | `{ text, summary? }`, `{ replace, summary? }`, `{ message }` or nothing |
| `wikimanitas.checks.onRun` | `{ check, page, settings }` | a list of `{ message, start, end, fix? }` |
| `runtime.onInstalled` | `{ reason: "install" \| "update", previousVersion? }` | nothing |

`page` is a copy: `{ wiki, title, text, selection: { start, end, text } }`. `replace` is the new text for the selection only. `start` and `end` count the way JavaScript does (UTF-16), the same as in the editor; Rust counts bytes, so the bridge converts them once and tests that with an emoji.

An event has one listener. A second `addListener` for the same event is an error, because two answers would leave the app guessing.

### Functions

| Function | What it does |
|---|---|
| `storage.local.get`, `.set`, `.remove`, `.clear` | as in browsers, 1 MB for each extension |
| `i18n.getMessage`, `i18n.getUILanguage` | reads `_locales`, in the language of the app |
| `runtime.getManifest`, `runtime.id` | as in browsers |
| `wikimanitas.net.fetch(url, { method, headers, body })` | step 4. Gives `{ status, headers, text }`. Never with cookies or a login |
| `wikimanitas.version` | `{ app: "0.16.0", api: 1 }` |
| `console.log`, `.warn`, `.error` | the last 200 lines, on the page of the extension in *Settings* |

`runtime.sendMessage` was in the first idea, but there is nobody to talk to: an extension has no second page. It comes back only if extensions ever get their own screen.

There are no timers and no DOM. `URL` and `TextEncoder` are left out until somebody needs them.

### Messages between Rust and the engine

One JSON object for each direction, so the engine can move to another process later without a change for extensions.

```
to the extension    { "v": 1, "id": 7, "event": "commands.onRun", "data": { ... } }
from the extension  { "v": 1, "id": 7, "call": 1, "name": "storage.local.get", "args": ["key"] }
answer to a call    { "v": 1, "id": 7, "call": 1, "ok": { ... } }     or  "error": { "code", "message" }
the result          { "v": 1, "id": 7, "result": { ... } }            or  "error": { "code", "message" }
```

Rust reads these into a `struct` for each message, with `deny_unknown_fields`. A message that does not fit ends the run.

### Versions of the API

- `api` is one number. A new function or a new optional field does not change it. Removing something, or giving it another meaning, does.
- The app supports the present number and the one before it. An older extension is switched off with a message that says why, not removed.
- An extension made for a newer number is refused with "This extension needs a newer version of WikiManitas."

## Limits and errors

| What | Limit |
|---|---|
| time for a command | 10 seconds of calculating, 30 seconds with the internet |
| time for a check | 2 seconds |
| memory | 64 MB, with a stack of 512 KB |
| text it gives back | 2 MB, the most MediaWiki accepts |
| remarks from a check | 200 |
| package | 5 MB zipped, 20 MB unpacked, 500 files |
| requests | 10 for each run, 2 MB for each answer |

These numbers are a first choice; step 1 measures whether they fit a page of 500 KB on a slow laptop.

The promise fails with an `Error` that has a `code`: `permission`, `limit`, `invalid`, `network` or `internal`. For the user there are three messages: "... took too long and was stopped.", "... gave an answer that WikiManitas does not understand." and "... failed: ...". An extension that fails three times in a row is switched off, with a button to try again.

The stop button of the app also stops an extension.

## How it runs

```
 PageDetail.svelte ──► extension_run ──► extensions/host.rs ──► QuickJS, on a thread of its own
        ▲                 (command)       checks permissions,     only sees the bridge
        │                                 limits and answers              │
        └──── the ordinary comparison ◄── a proposal ◄────────────────────┘
```

- New modules: `extensions/manifest.rs` (reading and checking), `extensions/package.rs` (unpacking), `extensions/host.rs` (the engine and the bridge), `extensions/store.rs` (what is installed, permissions, storage).
- The engine is the crate `rquickjs`. It can limit memory and stack, and has a function that is called while a script runs, which stops it when time is up. It needs a C compiler, as SQLite does already.
- Every run gets a **new** engine: nothing leaks from one page to the next, and there is nothing to clean up. What must last goes in `storage.local`.
- New tables, so `SCHEMA` goes up by one: `extension` (id, version, manifest, granted permissions, on or off, failures) and `extension_data` (id, key, value). The files are in the folder `extensions/` next to the database, in a folder with the hash of the package as its name.
- On computers the engine can move to a process of its own later, the way `--archive-tool` works now. A mistake in the engine then cannot reach the memory of the app. Step 1 decides whether that is needed from the start.

## Safety

What we protect: your account, your texts and drafts, your computer, and the wiki. Who we expect: somebody who writes a bad extension on purpose, a good extension that was taken over, and a wiki page made to mislead an extension.

| Danger | What stops it |
|---|---|
| publishes something in your name | there is no function for it. A proposal goes through the comparison, test mode and the emergency stop |
| calls a command of the app | the engine does not know Tauri. The only way out is the bridge, with a fixed list of names |
| steals text or a password | no internet without an address that you allowed; passwords are never in a message. **An extension that may read the page and use an address can send that text there.** The installation screen says so in one sentence |
| reaches your own network | `net.fetch` uses the check for public addresses that `source.rs` already has, again after every redirect |
| hangs or eats memory | limits on time, memory and size |
| writes outside its folder when unpacking | names with `..`, drives, links or an absolute path are refused; the unpacked size is counted while unpacking |
| gets more rights with an update | a new permission switches the extension off until you agree |
| hides a change in a big proposal | the comparison shows everything. The app always puts the name of the extension with the proposal |
| puts HTML in its name or a message | everything from an extension is shown as text, never as HTML |
| changes its files after you agreed | the hash of the package is checked at every start |

Two things stay risky, and the manual must say so: a proposal that looks right but is wrong, and a mistake in QuickJS itself.

In *Bot edits*, an extension does not count for "Save automatically" at first. Later perhaps, for each task and after a warning, as with a program.

An imported task file never installs an extension or switches one on. That is the same rule as for programs.

## Installing and managing

- *Settings*, *Extensions*: "Install from a file" for a `.zip` or `.xpi`. "Load a folder" is for developers, and is reloaded at every run.
- Before installing: name, author, version, the sentences of its permissions, and which keys are ignored. The button says "Install and allow".
- For each extension: on or off, its settings, its permissions, the log, "Update from a file" and "Remove", which also removes what it stored.
- No shop and no updates by itself in the first version. The app says where the package came from only if it knows, and never says that an extension is safe.
- Test mode works as always. Extensions are off after "Start without extensions", for when one gives trouble.
- On Android: the same engine, but only after the computers work.

## Steps

Each step can be released, and has a reason to stop.

1. **Try the engine.** *Done.* A module without a screen: run a script on a text, with the limits. Tests with an endless loop, a memory bomb, deep recursion and a slow regex, on Windows, macOS, Linux and Android in CI. Measure the time for a page of 500 KB and how much the installer grows. *Stop, or go back to the sandboxed frame, if a script cannot be stopped in time on every system.*
2. **Commands in the editor, from a folder.** *Done, from a file.* Manifest, bridge, `commands.onRun`, `i18n`, the button "Extensions", the comparison. Hidden behind a setting for developers. *Stop if two real extensions cannot be written with it.*
3. **Installing.** *Done, without the form for settings.* Package, permissions, storage, settings form, management, checks in the editor, the manual, and an example in `examples/`. This is the first version for everybody.
4. **Internet.** `host_permissions` and `net.fetch`. Only if there is an extension that needs it.
5. **Bot edits.** An extension as a part of "Edits", and "skip" with a reason.

Tests that stay: a set of hostile extensions in `src-tauri/tests/extensions/`, one for each row of the table under [Safety](#safety), which must all fail; and a screen test that installs the example, runs it and approves the proposal in test mode.

## Open questions

- Which extensions do people want? "Program" and find and replace already do much of this. Two or three real wishes should come before step 2.
- Is the name `wikimanitas` in the manifest enough, or should an extension without that key be refused? This plan refuses it, because it could not do anything.
- Do extensions need a warning when they are not signed? Signing without somebody who reviews them would only look safe.
