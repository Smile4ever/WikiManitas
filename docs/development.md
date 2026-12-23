# Developing WikiManitas

For people working on WikiManitas itself: building, tests, releases, translations and the layout of the code.
Installing and using it is covered in the [README](../README.md); what it can do is in [features.md](features.md).
A change users will notice also goes in the [changelog](../CHANGELOG.md), under the version that isn't released yet.

WikiManitas is a [Tauri 2](https://tauri.app) app: a Rust backend (`src-tauri/`) and a Svelte 5 interface (`src/`) in the system WebView.

## What you need

- **Rust** (stable) via <https://rustup.rs>.
- **Node.js** 20.19 or newer, or 22.12 or newer, with npm.
- **Windows:** the *Visual Studio Build Tools* with "Desktop development with C++". WebView2 normally comes with Windows 10 and 11.
- **macOS:** the Xcode command line tools (`xcode-select --install`).
- **Linux (Debian/Ubuntu):**
  ```
  sudo apt install build-essential curl file libssl-dev libwebkit2gtk-4.1-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
  ```

## Running from source

```
npm ci
npm start            # starts Vite and the app; changes in src/ reload at once
npm run quick        # a quick build without installer: src-tauri/target/debug/wikimanitas
```

Don't use a bare `cargo build` for this: the interface isn't built in then.

## Building

```
npm run release
```

The packages end up in `src-tauri/target/release/bundle/`:

- Windows: `nsis/` (a setup for one user, without admin rights);
- macOS: `macos/WikiManitas.app` and `dmg/`;
- Linux: `appimage/`, `deb/` and `rpm/`.

A package only works on the kind of system it was built on. No computer to build on? Every push builds all of them on GitHub: they are under *Artifacts* with the run.

The icons in `src-tauri/icons/` are made from `brand/logo.svg`: turn it into a PNG of 1024 pixels and run `npx tauri icon picture.png`.

## Tests and checks

```
cd src-tauri && cargo test --lib                # backend tests
cd src-tauri && cargo clippy -- -D warnings     # Rust lints
npm run i18n                                    # every text translated
npm run quick && TAURI_DRIVER=tauri-driver python3 test/e2e.py
```

The last one operates the real app against a simulated Wikipedia, Wikidata and AI (`test/mock_server.py`); nothing is sent to the real ones. It needs Linux with `tauri-driver`, `WebKitWebDriver` and `claude` in the PATH. Names after `e2e.py` run only those tests. `SHOTS=folder python3 test/e2e.py docshots` makes the screenshots in `docs/screenshots/`.

CI (`.github/workflows/ci.yml`) runs all of these on every push, and builds the app on Windows, macOS and Linux. When a screen test fails, its screenshots are under *Artifacts* with the run.

### Releasing

CI makes a GitHub release by itself. To release:

1. Raise the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` (CI refuses when they differ).
2. In `CHANGELOG.md`, change the heading `## 0.12.0 (not released yet)` into `## 0.12.0 (2027-01-15)`.
3. Get it onto `main` and push.

When the version is higher than the newest release tag (such as `0.12.0`, without a `v`) and the changelog no longer says *not released yet*, a push to `main` builds on all three systems and creates the release with every package and that version's changelog section as its text. Any other push only builds.

## Translations

The English text in the code is the key; while building, `i18n-plugin.js` collects the texts from the screens. The translations are in `src/languages/<code>.json`, one per language.

- `npm run i18n` says per language what is missing.
- Messages from Rust that every language needs are listed in `i18n-core.txt`. Rarer ones only have a Dutch translation; other languages show them in English.
- Text meant for the Dutch Wikipedia goes through `nl("…")` and is never translated; text for the AI goes through `asis("…")`.
- To correct a translation, change only the text after the colon, and keep `{0}`, `{1}` and so on.
- A new language: add its file in `src/languages/` and its code to `LANGUAGES` and `LOCALES` in `src/i18n.js`.

## Code layout

The interface is in `src/`, one Svelte file per screen. The backend is in `src-tauri/src/`:

| File | Contents |
|---|---|
| `lib.rs` | start, settings, keychain, and the list of commands the interface can call |
| `accounts.rs` | Wikipedia accounts: logging in, switching, passwords in the keychain |
| `workbench.rs` | tasks, queue, calculating and approving proposals, log |
| `rules.rs` | find and replace, corrections, categories, AutoWikiBrowser import |
| `templates.rs`, `templatehelp.rs` | templates and their parameters; help from TemplateData |
| `disambig.rs` | links to disambiguation pages |
| `dump.rs`, `bz2.rs` | searching a database dump, unpacking on all cores |
| `problemlist.rs` | reading and ticking off problem lists |
| `vandal.rs` | recent changes, risk score, AI view, reverting |
| `links.rs`, `iabot.rs` | dead links and archived versions; InternetArchiveBot's window |
| `article.rs`, `translate.rs`, `assessment.rs` | new article, translating, assessing |
| `wikidata.rs`, `wdwrite.rs` | reading Wikidata; writing, reverting and comparing |
| `scan.rs`, `source.rs`, `proposal.rs` | outdated sentences and protected parts; checking quotes, footnotes and warnings |
| `wiki.rs` | the MediaWiki API: lists, reading, saving |
| `ai.rs`, `claude_code.rs` | the two AI routes |
| `db.rs` | SQLite; raise `SCHEMA` when a table changes, and convert older databases there |
| `update.rs` | looks for a newer version on GitHub |

Some Dutch in the code is meant to be there: template and parameter names of the Dutch Wikipedia, edit summaries for it, words that signal an outdated sentence, and example text in the tests.
