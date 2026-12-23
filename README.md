<img src="merk/logo.svg" width="96" alt="">

# WikiManitas

**handy tools for Wikipedia editors**

*[Nederlands](README.nl.md)*

A desktop app for improving many Wikipedia pages in a row, as an alternative to AutoWikiBrowser. You see every change before it is saved. Built with Rust, Tauri 2 and Svelte 5.

> **Status: early version.** So far the app has only been tested against a simulated Wikipedia and Wikidata, on Linux. Start in test mode, then publish one small edit first.

![The start screen of WikiManitas](merk/start.png)

## What it does

| Part | In short |
|---|---|
| **Bot edits** | Build a list of pages, choose the edits, review each proposal |
| **Fighting vandalism** | Recent changes sorted by risk score, with optional AI explanation and revert |
| **Link maintenance** | Find dead links and archived versions, or open InternetArchiveBot with your list |
| **Edit a single page** | Editor with diff, preview, template help and Wikidata |
| **Assess and improve articles** | List what an article lacks and solve it point by point |
| **New article** | Write yourself, with an AI chat, or from a translation, all in one text |
| **Wikidata** | Link articles, fill in labels, compare infoboxes, add statements with a source |
| **Outdated sentences** | Find phrases like "currently" and propose an updated version |
| **Log** | Everything you published, with a revert button |

It started on the Dutch Wikipedia. These parts work on **any Wikimedia wiki**: bot edits, fighting vandalism, single pages, template help, Wikidata facts in the editor and InternetArchiveBot. The other parts follow the conventions of the Dutch Wikipedia and only work on the wiki set in Settings, normally nl.wikipedia.org.

The interface is available in Dutch, English, Chinese, Hindi, Spanish, Arabic, French, Bengali, Portuguese, Indonesian and Urdu. The translations were made with AI and have not been checked by native speakers. Corrections are welcome.

## Getting started

You need Rust, Node 20.19+ or 22.12+ and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```
npm install
npm run quick      # fast build without installer: src-tauri/target/debug/wikimanitas
npm start          # development mode with automatic reload
npm run release    # full release with installer
```

You can also have GitHub build the installers: run the "Installers" workflow under Actions. It targets Windows, macOS and Linux. The installers are not signed, so Windows and macOS show a warning.

### First use

1. In Settings, enter your bot user name and bot password (Special:BotPasswords). Add your main account if you want single-page edits and reverts to appear under your own name.
2. Choose an AI route, if you want to use AI:
   - **Claude Code:** install it yourself and run `claude auth login`. The app runs `claude -p` and never sees your login details.
   - **Anthropic API:** enter your own key.
3. Work in test mode first. It is on by default and publishes nothing.

Bot passwords and API keys are kept in your system's keychain.

## Bot edits

1. **List:** collect pages from a category, search, template, links, contributions, watchlist, recent changes, Wikidata (SPARQL), a Quarry result, a problem list on a wiki page or a database dump. Or paste titles.
2. **Edits:** find and replace with regular expressions, categories, templates and their parameters, images, links to disambiguation pages, dead links, clean-up, or an instruction for the AI.
3. **Review:** approve, reject or change each proposal. F1 shows all shortcuts.

Bot edits on another wiki are only saved after you confirm that your bot has permission there.

**Coming from AutoWikiBrowser?** Import your settings file: normal find-and-replace rules are taken over, advanced rules and C# modules are not. `<Typo>` rules, `$1` and `%%title%%` work too. Automatic saving, plug-ins, and moving, deleting or protecting pages are left out on purpose.

## Wikidata

- **Check:** see which articles lack an item, a Dutch label or a Dutch description, and fill them in line by line.
- **In the editor:** see each value with its date and source, and insert it with the source as a footnote. "Imported from Wikipedia" does not count as a source.
- **Compare with the infobox:** for each field, choose whether to put the Wikidata value in the article or the article's value on Wikidata.
- **Add statement:** with a date and a source from the article's footnotes. A source is required, except for images, "instance of", the official website and identifiers.
- **In bot edits:** `%%wikidata:P569%%` fills in the current value. If the app cannot tell which value applies, it skips that action.

If someone changed a value in the meantime, nothing is overwritten. Edits to existing items can be reverted from the Log; creating a new item cannot. Writing to Wikidata always happens one edit at a time.

## AI

AI is optional. It only makes proposals, and you approve, change or reject them.

- An AI edit only counts if the old text occurs exactly once on the page.
- For new articles the AI only uses sources you added. The app removes invented footnotes and reports numbers that appear in no source.
- Claude Code only gets web search: no files, commands, hooks or MCP servers.
- You can set a limit in tokens or dollars per run.

You remain responsible for what you publish. Check your wiki's rules on AI-generated text: on the Dutch Wikipedia there is no consensus on it, and such articles may be deleted.

## Safeguards

- Saving only happens after a click, one page at a time, with an adjustable pause for bot edits.
- If a page changed in the meantime, nothing is saved.
- If someone writes on your bot's talk page, saving stops until you mark the message as read.
- Pages with `{{nobots}}` or `{{meebezig}}` (the Dutch "in use" template) are skipped.
- InternetArchiveBot is the exception: it runs in its own window and saves without a proposal, so it is not available in test mode.

## Development

```
node sleutels.mjs                    # are all translations complete?
cd src-tauri && cargo test --lib     # tests of the core
npm run quick && TAURI_DRIVER=tauri-driver python3 test/e2e.py
```

The last command operates the real app against a simulated server (`test/nep_server.py`). It needs `tauri-driver`, `WebKitWebDriver` (Linux) and `claude` in your PATH. Nothing is sent to Wikipedia or Anthropic.

The code, comments and commit messages are in Dutch. Dutch interface text is also the key for translations, which are in `src/talen/<code>.json`. The [Dutch README](README.nl.md) describes every part in more detail and lists what each source file does.

## Licence

GPL-3.0, see [LICENSE](LICENSE).

WikiManitas is an independent project. It is not affiliated with or endorsed by the Wikimedia Foundation or Anthropic.
