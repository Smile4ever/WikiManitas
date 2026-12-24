# Writing an extension

An extension adds buttons and checks to the editor of WikiManitas. You need to know some JavaScript. How to install one is in [the manual](manual/settings.md#extensions), and why it works like this in [the plan](extensions-plan.md).

- [Start with the example](#start-with-the-example)
- [The manifest](#the-manifest)
- [What your code gets and gives](#what-your-code-gets-and-gives)
- [Functions](#functions)
- [Limits](#limits)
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

The layout is that of a browser extension, Manifest V3. An extension for a browser does not work in WikiManitas: it is about tabs and web pages, and there are none.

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

## When something goes wrong

*Settings*, *Extensions* shows what your extension wrote the last time with `console`, and the errors with their line numbers.

| Message | Usually |
|---|---|
| "... gave an answer that WikiManitas does not understand." | there is no listener for the event, a place is outside the text, or `page.propose` is missing in the manifest |
| "... took too long and was stopped." | a loop without an end, or a regular expression that tries too many ways |
| "... failed: ..." | an error in your code; the rest of the line is its message |
