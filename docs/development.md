# Developing WikiManitas

For people working on WikiManitas itself: building, tests, releases, translations and the layout of the code.
Installing it is covered in the [README](../README.md), using it in the [manual](manual/index.md); what it can do is in [features.md](features.md).
The manual in `docs/manual/` is only in English.
A change users will notice also goes in the [changelog](../CHANGELOG.md), under the version that isn't released yet.

WikiManitas is a [Tauri 2](https://tauri.app) app: a Rust backend (`src-tauri/`) and a Svelte 5 interface (`src/`) in the system WebView.

## What you need

- **Rust** (stable) via <https://rustup.rs>.
- **Node.js** 20.19 or newer, or 22.13 or newer, with npm.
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

After `npm run quick` and `npm run release`, `old-builds.mjs` removes old builds: `src-tauri/target` in other copies of WikiManitas in the temporary folder of your computer, and `wikimanitas-old*.exe` in this copy. It keeps a build that was used in the last hour or whose app is still open, and never touches copies elsewhere. `node old-builds.mjs --dry-run` only says what would go.

### Restarting the app after a build

```
npm run quick && npm run restart
```

`restart.mjs` replaces the app that is open by the build in `src-tauri/target/debug/`, and loses nothing. While it is open, the app keeps a small file `running/<process>.json` in its data folder: the process, the program, the version, since when it runs, and whether it is busy and with what kind of work. It has no names of pages, tasks or accounts, and goes away when the app ends (`status.rs`).

- **Something is running:** the script says what, closes nothing and stops with an error. Try again later.
- **Nothing is running:** it closes the windows in the usual way, never by force, waits until the app is gone, starts the new build and checks that its window reacts. If work begins at the last moment, the app asks its own question and the script does not start anything.
- **The app cannot say it**, because it is older than 0.22.0 or has another data folder (`WIKIMANITAS_DATA`): the script closes nothing. Look in the app yourself, and use `npm run restart -- --close-unknown` if nothing is running there.
- **More than one copy is open:** close the ones you don't need, or use `--all`.

`--dry-run` only says what would happen, and `--exe=<file>` starts another build. Closing only works on Windows; on macOS and Linux, close the app yourself first.

Work that `AppState::start` doesn't know of, such as a new command that asks the AI, needs a line with `running::beside`. Otherwise the app closes without asking.

## Building

```
npm run release
```

The packages end up in `src-tauri/target/release/bundle/`:

- Windows: `nsis/` (a setup for one user, without admin rights);
- macOS: `macos/WikiManitas.app` and `dmg/`;
- Linux: `appimage/`, `deb/` and `rpm/`.

A package for a computer only works on the kind of system it was built on. No computer to build on? Every push builds all of them on GitHub: they are under *Artifacts* with the run.

### Android

You need a JDK (21), and the Android SDK with the versions that the job `android` in `.github/workflows/ci.yml` installs; Android Studio brings both. Set `JAVA_HOME`, `ANDROID_HOME` and `NDK_HOME`, then:

```
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
npm run tauri android build -- --debug --apk --target x86_64      # for the emulator, no key needed
npm run tauri android build -- --apk --target aarch64 --target armv7
```

The package ends up in `src-tauri/gen/android/app/build/outputs/apk/universal/`. `src-tauri/gen/android/` was generated once by Tauri and is kept in git, because it has changes of our own: the room around the system bars and the keyboard, no copy to Google's cloud, and signing.

Android only installs a signed package, and only updates an app with a package signed with **the same key**. Lose the key, and everyone has to remove the app, with its tasks and drafts, before they can install a newer version. So make one once, and keep a copy in a safe place outside the repository:

```
keytool -genkeypair -keystore wikimanitas.jks -alias wikimanitas -keyalg RSA -keysize 4096 -validity 10000
```

- **For CI:** in the repository on GitHub, under *Settings › Secrets and variables › Actions*, add `ANDROID_KEYSTORE` (the file as base64, from `base64 -w0 wikimanitas.jks`) and `ANDROID_KEY_PASSWORD` (letters and digits only). Without them CI makes a package with a key for once, under *Artifacts* as `Test-Android`. That one is good for a test and never becomes part of a release.
- **On your own computer:** put `storeFile=`, `password=` and `keyAlias=wikimanitas`, each on a line, in `src-tauri/gen/android/keystore.properties`. Git ignores that file.

On Android some parts are switched off: `PHONE` in `src/phone.js` hides them on the screen, `cfg(mobile)` or `cfg(target_os = "android")` leaves them out of the backend. The screen tests don't run on Android, so try a change to the layout in a narrow window as well.

The icons in `src-tauri/icons/` are made from `brand/logo.svg`: turn it into a PNG of 1024 pixels and run `npx tauri icon picture.png`.

## Tests and checks

```
cd src-tauri && cargo fmt --check               # layout of the Rust code; without --check it is repaired
cd src-tauri && cargo test --lib                # backend tests
cd src-tauri && cargo clippy -- -D warnings     # Rust lints
npm run format:check                            # layout of the code in src/; npm run format repairs it
npm run typecheck                               # types in the interface, from comments (JSDoc)
npm run lint                                    # ESLint: mistakes in the interface, not layout
npm run i18n                                    # every text translated
node --test test/*.test.js   # comparing two lines, answers of the AI, singular and plural, addresses and shortcuts for extensions, points that are dealt with, what is in the bar at the top, the form for a template, names and calls that do not exist, names of buttons in the help of the AI, names of conversations
npm run quick && TAURI_DRIVER=tauri-driver python3 test/e2e.py
```

`typecheck` and `lint` cover everything in `src/`, except the files in `unchecked.js`, of which there are none now. A new file is covered by itself. `node typecheck.mjs all` also shows what is wrong in the files that are left out. The code stays JavaScript: say what something is in a comment, such as `/** @type {Tab[]} */`. A value without a type counts as `any`, so it is not checked. The types of the shared data are in the module that owns it: `Shared`, `Settings` and `Account` in `shared.svelte.js`, `Tab` in `tabs.svelte.js`, `Chat` in `chats.svelte.js`. A property that a component can do without needs a default, if only `= undefined`.

The last one in the list operates the real app against a simulated Wikipedia, Wikidata and AI (`test/mock_server.py`); nothing is sent to the real ones. On Linux it needs `tauri-driver`, `WebKitWebDriver` and `claude` in the PATH; on Windows only Node.js and `claude`: there `npm run quick`, then `python test/e2e.py`. macOS has no driver. Names after `e2e.py` run only those tests. `SHOTS=folder python3 test/e2e.py docshots` makes the screenshots in `docs/screenshots/`.

The screen tests run up to four at the same time, each in a process of its own with its own ports and data folder, so another run can go on beside it. Each run first removes the data folders of earlier runs that were not used in the last hour. `JOBS=1` runs them one after the other, `JOBS=2` helps when the computer is short of memory. The tests are in `test/screens/`, a file per part of the app. A test is a list of steps; the functions of those steps are below it, and their names say what the user does. What every test needs, such as `click`, `fill` and `text`, is in the class `App` in `test/screens/app.py`. The answers of the simulated server are in `test/mock/`. A new test also goes in the list `TESTS` in `test/e2e.py`, the longest ones first. In a test, use `MOCK` for the address of the simulated server, never a fixed port. Wait with `wait` or `text` for the screen, and with `until` for what the app keeps, rather than a fixed time. `black test` lays out the Python code (`pip install black`).

The search of "Five small things" also runs without a window against the simulated wiki. Start `python3 test/mock_server.py 8099`, set `WIKIMANITAS_TEST=1`, `WIKIMANITAS_WIKIDATA=http://127.0.0.1:8099/wd`, `WIKIMANITAS_ARCHIVE=http://127.0.0.1:8099/archief`, `FIVE=http://127.0.0.1:8099/w/api.php` and `FIVE_ABOUT="kleine dingen"`, and run `cargo test --lib five::tests::live -- --ignored --nocapture`. It must print one of each kind.

`src-tauri/src/robust.rs` sends random, broken and long wikitext through everything that reads or changes it. `ROBUST=30000 cargo test --lib robust -- --nocapture` does that thoroughly, in a few minutes, and prints what is slow.

CI (`.github/workflows/ci.yml`) runs all of these on every push, and builds the app for Windows, macOS, Linux and Android. When a screen test fails, its screenshots are under *Artifacts* with the run. The screen tests run on Linux and on Windows; the job *Screen tests (Windows)* is new and never makes a run fail, so look at it yourself.

The job *Known vulnerabilities* in CI runs `npm audit` and `cargo audit`. It never blocks a build, so look at it before a release. The actions in the workflow are fixed to a commit; Dependabot proposes newer ones once a month (`.github/dependabot.yml`).

### Testing the verdict on sources

The AI can say whether a source supports a sentence (`claimcheck.rs`), and that verdict also stands with the facts from other languages (`abroad.rs`). A wrong "yes" is worse than no answer, so there is a test. If it fails, make `TESTED` in `claimcheck.rs` `false`: the app then only shows the sentence and its source. Run it again when you change the question to the AI.

1. `test/claims.json` has 200 footnotes with a verdict. For new ones, remove it first: `cargo test --lib collect_claims -- --ignored --nocapture` takes 200 sentences with their source from random articles, 100 in English and 100 in Dutch, and writes them to `test/claims.json`. In 60 of them it changes a number.
2. Only for new ones: read each source and fill in `verdict`: `yes`, `partly`, `no` or `unclear`. Do this before you see what the AI says.
3. `cargo test --lib judge_claims -- --ignored --nocapture` has the AI judge them, and prints a table with the differences. This uses your allowance or costs money. `CLAIMS_MODEL` and `CLAIMS_ROUTE` choose another model or route.
4. It passes with at least 200 judged and at most 2 times a wrong "yes".

Look at "Could not be checked" too: above half, the verdict is honest but of little use.

The result of 28 December 2026, with the standard model:

| | |
|---|---|
| the AI said "yes" | 28 times, 2 of them wrong. Those two sources did not load when they were judged, so they count as wrong |
| sentences with a changed number | 60, none of them got a "yes" |
| could not be checked | 81 of 200, nearly always because the website did not give its text |
| too strict | 8 sentences got "partly" and should have had "yes" |

**No person judged these 200:** Claude read the sources and wrote down its verdicts before it saw those of the AI in the app. That is not independent. With 28 times "yes" the test is also small. Somebody who judges them again makes it worth more.

The texts of the sources are not in `test/claims.json`, because of copyright.

`cargo test --lib copied_claims -- --ignored --nocapture` looks in the same sources for sentences that look copied (`copied.rs`), without AI. On 1 January 2027 it read 126 of them and reported none; the longest row of the same words was 9. So it says something about false alarms, not about what is missed.

### Releasing

CI makes a GitHub release by itself. To release:

1. Raise the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` (CI refuses when they differ).
2. In `CHANGELOG.md`, change the heading `## 0.12.0 (not released yet)` into `## 0.12.0 (2027-01-15)`.
3. Check that `src/newsummary.js` sums up this version in a few sentences. The start screen shows them once after the update, translated.
4. Get it onto `main` and push.

When the version is higher than the newest release tag (such as `0.12.0`, without a `v`) and the changelog no longer says *not released yet*, a push to `main` creates the release, with that version's changelog section as its text. Any other push only builds.

The release appears as soon as the tests of the code passed and the package for Windows is there. It does not wait for the screen tests, so run those yourself before you release (`python test/e2e.py`). Android and Linux are added when they are ready, and then macOS: GitHub sometimes has no Mac free for hours. If GitHub cancels that build because it has no Mac, `.github/workflows/retry-mac.yml` starts it again, for up to five hours. After that, or when the build itself failed, choose *Re-run failed jobs* in that run; the package is then still added. `.github/publish.sh` does the work, and also updates the checksums (`SHA256SUMS`). Until a package is there, the app on that system keeps trying by itself.

### Letting the app update itself

The app installs a new version by itself with `tauri-plugin-updater`. It reads `latest.json` in the newest release, which `.github/latest.mjs` makes, and accepts a package only if it is signed with the key of the project **for that version**. The public half of the key is in `src-tauri/tauri.conf.json`.

- **The key** was made once with `npx tauri signer generate`. Keep the file and its password safe, outside git, with a copy. If the key is lost, everybody has to download the next version by hand; if it leaks, somebody else can sign a version.
- **For CI:** add the secrets `UPDATE_KEY` (the content of the key file) and `UPDATE_KEY_PASSWORD`. Only `main` gets them. Without them a release still has every package, but the app can't install it by itself and only links to it.
- **Who gets it:** the installer for Windows, the app for macOS and the AppImage. `.deb`, `.rpm`, Android and a copy that you built yourself only get the link.
- **Test:** `python test/e2e.py updates` uses a key of its own and stops just before installing. Installing itself can only be tried with two real releases.

### Signing for Windows and macOS

Without the secrets below, the packages for Windows and macOS are not signed, and SmartScreen and Gatekeeper warn people. With them, `package.yml` signs by itself. If only some secrets of a system are there, or if they are wrong, the build stops with the reason; remove all of them for that system to go on without signing. Only `main` gets them. This is apart from the key of the updater and that of Android. Prices and conditions are those of 2 January 2027. The signing itself has not run yet: watch the first release with it.

**Windows: [SignPath Foundation](https://signpath.org/terms.html)**, free for open source. Windows then shows *SignPath Foundation* as the publisher. SmartScreen can still warn until enough people have downloaded the app: [no certificate prevents that any more](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation). [Azure Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart) is cheap, but takes individuals only from the United States and Canada.

1. Turn on two-factor authentication on GitHub. Put a part *Code signing policy* in the README, also linked from the download page: who writes, reviews and approves (with a link to their GitHub profile), a link to [what the app sends](manual/safety-and-privacy.md), and, once you are accepted, the sentence "Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org)".
2. Apply at <https://signpath.org/apply>. They look at the reputation of the project and may refuse.
3. At SignPath, make a project with the slug `WikiManitas` and this repository, link the trusted build system *GitHub.com* to it, and paste `.github/signpath.xml` as its default artifact configuration.
4. Give it a signing policy `release-signing` with the release certificate: a CI user as submitter, and yourself as approver.
5. On GitHub, add the secrets `SIGNPATH_API_TOKEN` (the token of the CI user) and `SIGNPATH_ORGANIZATION_ID`.
6. From then on, approve **two** requests at <https://app.signpath.io> for each release: first the app, and some minutes later the installer with that app in it. The release waits for them, two hours each. Too late? Choose *Re-run failed jobs*. Other pushes ask for nothing and stay unsigned.

The uninstaller and the plugins of NSIS in the installer stay unsigned.

**macOS: the [Apple Developer Program](https://developer.apple.com/programs/)**, 99 USD a year, also for individuals. Apple then checks each package (notarization), and macOS only asks whether you want to open an app from the internet. Your legal name is in the signature. There is no free way to this. You don't need a Mac:

1. Turn on two-factor authentication for your Apple Account, and enrol as an individual at <https://developer.apple.com/programs/enroll/>.
2. In Git Bash, in a folder outside the repository:
   ```
   openssl genrsa -out mac.key 2048
   MSYS_NO_PATHCONV=1 openssl req -new -key mac.key -subj "/CN=WikiManitas" -out mac.csr
   ```
3. At <https://developer.apple.com/account/resources/certificates>, make a **Developer ID Application** certificate with `mac.csr`, choose *G2 Sub-CA*, and download it. Also download [the certificate above it](https://www.apple.com/certificateauthority/DeveloperIDG2CA.cer). Then, with a password of your own when it asks:
   ```
   openssl x509 -inform der -in developerID_application.cer -out app.pem
   openssl x509 -inform der -in DeveloperIDG2CA.cer -out g2.pem
   openssl pkcs12 -export -legacy -inkey mac.key -in app.pem -certfile g2.pem -out mac.p12
   base64 -w0 mac.p12 > mac.txt
   ```
4. In [App Store Connect](https://appstoreconnect.apple.com/access/integrations/api), under *Users and Access › Integrations*, make a **team key** with the role *Developer*. You can download the `.p8` only once.
5. On GitHub, add five secrets: `APPLE_CERTIFICATE` (the content of `mac.txt`), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_API_ISSUER` (the issuer ID above the keys), `APPLE_API_KEY` (the ID of the key) and `APPLE_API_KEY_P8` (the content of the `.p8`, with its first and last line).
6. Keep `mac.key`, `mac.p12`, the password and the `.p8` safe, outside git. From then on every push to `main` makes a signed package. The first check by Apple can take hours.

After the first signed release, change what the [README](../README.md) and [the manual](manual/getting-started.md) say about unsigned packages.

## Translations

The English text in the code is the key; while building, `i18n-plugin.js` collects the texts from the screens. The translations are in `src/languages/<code>.json`, one per language.

- `npm run i18n` says per language what is missing.
- Messages from Rust are listed in `i18n-core.txt`, and every language needs all of them. A message that is not there appears in English.
- Text meant for the Dutch Wikipedia goes through `nl("…")` and is never translated; text for the AI goes through `asis("…")`.
- `src/singular.js` turns "1 pagina's" into "1 pagina" in Dutch messages, and "1 pages" into "1 page" in English ones. Add a noun there when a new message counts something else.
- To correct a translation, change only the text after the colon, and keep `{0}`, `{1}` and so on.
- A new language: add its file in `src/languages/` and its code to `LANGUAGES` and `LOCALES` in `src/i18n.js`. Does it run from right to left? Add it to the list in `loadLanguage` too. Check that `language_name` in `src-tauri/src/assistant.rs` knows the code, so the AI answers in it.

## Logging in through the browser (OAuth)

The app logs in with OAuth 2.0. WikiManitas is registered on Meta-Wiki: its key is `CLIENT_ID` in `src-tauri/src/oauth.rs`. That key is public, everybody can see it in the [list of applications](https://meta.wikimedia.org/wiki/Special:OAuthListConsumers).

**The secret that came with it may never be in the code, in Git or in the app.** Anyone can read what is in an installed app, so WikiManitas is a public client that uses PKCE, and does not need the secret. Keep it outside this folder. `.gitignore` refuses the usual names, as a last resort.

The [registration](https://meta.wikimedia.org/wiki/Special:OAuthListConsumers/view/a58bd41c0230a112b806c6e058dc4740) was approved on 1 January 2027, so every build offers this login on all Wikimedia wikis. Until a new registration is approved, only its owner can log in with it: replace the key only after that. The permissions of a registration cannot change afterwards: for more, register a new version and replace the key.

To register a version:

1. Log in on Meta-Wiki with the account that will own the app, with a confirmed email address, and open <https://meta.wikimedia.org/wiki/Special:OAuthConsumerRegistration/propose>. Choose an **OAuth 2.0** client.
2. Fill in:
   - **Callback URL:** `http://127.0.0.1/wikimanitas`. The app listens on a free port it picks each time; the server ignores the port for this address.
   - **Owner-only:** off. An owner-only client cannot log in through the browser.
   - **Client is confidential:** off. Anyone can read a secret in an installed app, so the app uses PKCE instead.
   - **OAuth flow:** the one where users log in and give permission (*authorization code*), not client credentials. An older form asks for the grant types instead: choose *Authorization code* and *Refresh token*. Without refresh tokens, users have to log in again every few hours, so the app refuses.
   - **Applicable project:** all projects.
   - **Permissions:** high-volume (bot) access, edit existing pages, edit protected pages, create/edit/move pages, patrol changes to pages, rollback changes to pages, view and edit your watchlist, and read your notifications. These are the same as for a bot password. The approved registration has no permission to delete or protect pages, so administrators need a bot password for that.
3. Copy the **client application key**. The secret is not needed.
4. Put the key in `CLIENT_ID`, and log in under *Accounts* in a build of your own.

This flow has been tested against a simulated wiki and against Wikimedia itself. On wikis outside Wikimedia it uses `rest.php` next to `api.php`, and needs a client ID from that wiki.

Each account keeps its client ID and refresh token in the keychain. Wikimedia replaces the refresh token every time it is used, so `accounts.rs` saves the new one at once.

## Code layout

New here? Read [architecture.md](architecture.md) first: it follows one click through the code and has recipes for the most common changes. [extensions-plan.md](extensions-plan.md) explains the choices behind extensions, and what may come later. [dream-plan.md](dream-plan.md) is about where WikiManitas could go in the long run.

The interface is in `src/`, one Svelte file per screen. `App.svelte` is the window around them; its parts are listed below. `WikiText.svelte` is the text field for wikitext: an ordinary text field with a layer of colours under it, made by `highlight.js`. `mask.js` covers what is not markup of the page itself (comments, templates, links); `wikitable.js` reads and writes tables with it, and `section.js` is the view on one section. `phone.js` says whether the app runs on Android.

The parts of the window:

| File | Contents |
|---|---|
| `App.svelte` | puts the parts together, and keeps what they share: where the tabs are, what is in the toolbar, the settings, and the start of the app |
| `overlay.svelte.js` | what is open over the screens: a menu, a panel, the shortcuts, what you are dragging |
| `TopBar.svelte`, `HeaderPanel.svelte` | the toolbar, and the panel that opens under one of its buttons |
| `TabRow.svelte`, `TabColumn.svelte` | the open tabs, and the column around them when they are at the side |
| `TabScreen.svelte` | which screen belongs to which kind of tab |
| `ContextMenu.svelte` | the menu of a right-click |
| `StatusLine.svelte`, `Alerts.svelte`, `StopSwitch.svelte` | the line at the bottom, and the messages that stay until you close them |
| `AppKeys.svelte` | the keys that work everywhere. Those of one screen are in that screen |
| `TabKeeper.svelte`, `BackgroundWork.svelte`, `WindowTitle.svelte` | show nothing: keeping the tabs, what happens by itself (reminders, updates, scheduled tasks), and the title of the window |
| `talkmessage.svelte.js` | a new message on your own talk page |

Above the text field of an article is `Toolbar.svelte`. It keeps the edit summary and everything that changes the text, and passes those functions to its parts:

| File | Contents |
|---|---|
| `EditorChat.svelte` | the AI beside the text: the conversation, its proposals, and the questions that are ready to ask |
| `FindBar.svelte`, `finder.svelte.js`, `findreplace.js` | find and replace: the fields and buttons, what you look for, and the searching itself |
| `VisualWork.svelte` | what comes back from the visual editor of the wiki |
| `TableInText.svelte` | opens the table at the cursor as a grid, and puts it back |

`Workbench.svelte` is the screen of a task. It keeps the task, its pages and the page you review, and all commands that change them. Its parts only show something and call what they are given:

| File | Contents |
|---|---|
| `TaskHeader.svelte`, `TaskBusy.svelte`, `ComputerOff.svelte` | above every step: the name and the steps, how far a busy task is, and the countdown before the computer goes off |
| `List.svelte`, `Rules.svelte`, `TaskRun.svelte` | steps 1, 2 and 3 |
| `TaskPages.svelte`, `PageDetail.svelte`, `ReviewNotice.svelte` | step 4: the pages on the left, and beside them the page you review, or why there is none |
| `PagesPerRound.svelte` | a field that steps 3 and 4 share |
| `SoftwarePlan.svelte` | the task that looks for new versions of software |
| `taskconfig.js` | whether the settings of a task would change anything |

The backend is in `src-tauri/src/`:

| File | Contents |
|---|---|
| `lib.rs` | the start of the app, the list of modules and the list of commands the interface can call |
| `state.rs`, `progress.rs`, `macros.rs` | what the whole app shares while it runs; telling how far a long task is; `lazy!` for patterns |
| `running.rs`, `status.rs` | what is running now, for the question on closing (`window.rs`) and for `restart.mjs` |
| `preferences.rs`, `messages.rs`, `browser.rs` | settings, keychain, open tabs; messages on your talk page; opening links in the browser |
| `crash.rs`, `family.rs` | internal errors in a file, for a report; ending a program with everything it started. Start a program that can take long with `family::start`, not with `spawn` |
| `accounts.rs` | Wikipedia accounts: logging in, switching, passwords in the keychain |
| `keychain.rs` | the place of a password or key in the keychain of each system |
| `days.rs` | today, reading a date, and a time on the clock of this computer. Use `days::read` for a date, not `parse`, which also takes a time behind it |
| `grants.rs` | what the permissions are called on the wiki, and which ones a login still misses. `src/botpassword.js` reads a bot password from the text of the page that gives it |
| `oauth.rs` | logging in through the browser: asking for permission and renewing it |
| `workbench/` | tasks: `list.rs`, `compute.rs` (one proposal), `queue.rs` (a series, and saving automatically), `groups.rs` (approving identical changes together), `schedule.rs` (starting at a set time, and the runs), `approve.rs`, `revert.rs`, `log.rs`, `figures.rs` (edits per week), `ai.rs` and more |
| `rules/` | text in, text out: `replace.rs`, `pattern.rs` (.NET patterns), `fixes.rs` (corrections), `categories.rs`, `skip.rs`, `importing.rs`, `summary.rs`, `phrases.rs` (summaries in the language of the wiki; those of the screens are in `src/phrases.js`) |
| `tidy.rs` | more standard corrections, after the general fixes of AutoWikiBrowser |
| `awb.rs` | reading an AutoWikiBrowser settings file |
| `rules/unlink.rs` | removing links to a site, with their footnotes and list items |
| `classes.rs` | the class of an article, for templates on its talk page |
| `table.rs`, `typoscan.rs` | lists from a CSV table; searching the wiki for words from a spelling list |
| `program.rs`, `module.ps1`, `wikifunctions.cs` | the user's own program or script on each page, and modules for AutoWikiBrowser, compiled by PowerShell, with our own version of the functions of AWB they use most. Never take a program from an imported file, and never switch on a module from one |
| `listtools.rs` | keeping or removing waiting pages, Check Wikipedia, links on a web page |
| `websearch.rs` | a list from Google, Bing or DuckDuckGo: the user searches in a window, the app reads the links |
| `visual.rs`, `visual.js` | the visual editor of the wiki in a window of its own, with the text from the app. The script in that window replaces every way to publish by giving the text back. It uses internals of VisualEditor, so if the button stops working, look there first |
| `talk.rs`, `talktext.rs`, `wiki/talk.rs` | talk pages as a conversation: the commands and drafts; reading and answering in the wikitext itself, for wikis without DiscussionTools; and DiscussionTools. The screen is `Talk.svelte`, with each topic in a closed-off frame (`TalkFrame.svelte`, `talk.js`) |
| `pageaction.rs` | move, delete, protect and watch; `page_move` in `workbench/single.rs` also takes along what you have open of a page |
| `power.rs` | keeping the computer awake, sleep and shutdown, `--task` and `--start` |
| `opening.rs` | pages that the browser sends with `wikimanitas://open?url=…`, also when the app is open already. Any website can use such an address: it may open a page and do nothing else |
| `rules/examples.rs`, `workbench/rulesets.rs` | the examples with a rule, and which ones fail; rules kept under a name |
| `rulewrite.rs` | a rule written by the AI from a description, tried on its examples and on pages from the list |
| `risk.rs` | what can go wrong with find and replace: tries the rules, asks the AI, and checks its answer |
| `templates.rs`, `templatehelp.rs` | templates and their parameters; help from TemplateData |
| `disambig.rs` | links to disambiguation pages |
| `dump.rs`, `dumpsearch.rs`, `bz2.rs` | searching a database dump, unpacking on all cores |
| `problemlist.rs` | reading and ticking off problem lists |
| `quarry.rs` | Quarry: reading results, making queries, and its window |
| `pagesets.rs` | lists from PetScan and PagePile, for this wiki or with items on Wikidata |
| `followai.rs` | the AI that sorts changes on the watchlist and ticks pages that can go |
| `quarryai.rs` | a query for Quarry, written by the AI from a description, and what the app checks in it |
| `vandal.rs`, `wiki/vandal.rs` | recent changes, risk score, AI view, reverting |
| `vandalfilter.rs` | the filters of "Fighting vandalism", and how far the app looks for changes that fit |
| `vandaluser.rs` | the recent edits by one user, with consecutive ones together |
| `follow.rs`, `wiki/follow.rs` | watchlist, notifications and patrolling |
| `reminder.rs` | reminders with a page |
| `links.rs`, `iabot.rs` | dead links and archived versions; InternetArchiveBot's window |
| `sources.rs`, `wikidate.rs` | citation templates and their parameters per wiki; dates in the language of a wiki |
| `wikify.rs` | what "Wikify" would work on, found without AI: months with a capital, HTML and Markdown, hardly any links |
| `check.rs` | looks over a text in the editor: markup, and what its links lead to |
| `cite.rs` | a footnote from an address or number, with Citoid and the citation maps of the wiki |
| `images.rs` | images on Wikimedia Commons |
| `history.rs` | earlier versions of a page |
| `merge.rs` | puts two edits of the same text together, if they are in different places |
| `ideas.rs` | subjects for new articles: wish lists and other languages |
| `article.rs`, `translate.rs`, `assessment.rs` | new article, translating, assessing |
| `wikidata.rs`, `wdwrite.rs`, `wditem.rs` | reading Wikidata; writing, reverting and comparing; one whole item, of which everything the user did not touch goes back unchanged |
| `wdlang.rs` | Wikidata per language: codes, dates, numbers, footnotes, and which field of an infobox belongs to which property |
| `sentences.rs`, `scan.rs`, `source.rs`, `proposal.rs` | outdated sentences and protected parts; checking quotes, footnotes and warnings |
| `signals.rs`, `checklist.rs` | what differs per language: signal words, abbreviations and summaries; template and heading names for assessing |
| `wiki/` | the MediaWiki API: `login.rs`, `lists.rs`, `pages.rs` (reading), `save.rs`, `history.rs`, `services.rs` |
| `assistant.rs` | picks the AI route and keeps count of the usage |
| `claude_code.rs`, `codex.rs`, `copilot.rs`, `ai.rs`, `openai.rs`, `openrouter.rs`, `ollama.rs` | the AI routes: Claude Code, Codex, GitHub Copilot, the API of Anthropic, those of OpenAI and OpenRouter (`openai.rs` does both; `openrouter.rs` connects through the browser), and Ollama. `claude_code.rs` also has what the three programs share, and `ai.rs` what the two APIs share |
| `claude_limit.rs` | how much of the limit of a Claude subscription is used |
| `claims.rs` | a sentence and the footnotes behind it, from a text and a position. No network and no AI |
| `claimcheck.rs`, `claimtrial.rs` | a sentence next to its source, and the verdict of the AI, which the app checks and only makes more careful; the [test](#testing-the-verdict-on-sources) with 200 footnotes |
| `abroad.rs` | what articles in other languages have: subjects and sources by their links, and facts with the AI |
| `release.rs` | the day a version came out: from GitHub, or from the page that an article on Tweakers links to, which opens in a window |
| `autostart.rs` | opening the app when you log in to your computer |
| `versions.rs` | new versions of software from the feed of Tweakers, next to Wikidata |
| `five.rs` | five small things: finding them, and what became of them |
| `fiveai.rs` | the AI works those out, and the app checks its answers |
| `help.rs` | "AI, help me!": answers with the manual, which is built in. A new page in `docs/manual/` also goes in its list, and a new screen in `about` |
| `archive.rs` | the AI's tool for archive links; Claude Code, Codex and GitHub Copilot start the app themselves with `--archive-tool` to use it over MCP |
| `extensions/` | extensions in the editor: `manifest.rs` and `package.rs` read one, `store.rs` keeps it, `host.rs` starts the app itself with `--extension-engine` for each run and ends it in time, `engine.rs` and `prelude.js` are what runs there. Extensions for pages: `web.rs` serves their documents, `web.js` is what they get as `browser`, `shell.js` is the frame around a preview, `userscript.rs` makes such an extension from a user script, `wikiscripts.rs` makes one from the scripts in your `common.js`, which `wikiscripts.js` runs, and `src/webext.svelte.js` with the files `src/webext-*.js` beside it does what they ask; its first lines say what is in which file. `catalog.rs` has the list for the catalog and gets the rest from addons.mozilla.org |
| `backup.rs` | a daily copy of the database, putting one back, and starting with a damaged one |
| `carried.rs` | which preferences go along in a backup for another place, as an explicit list; other settings stay out |
| `db.rs` | SQLite; raise `SCHEMA` when a table changes, and convert older databases there |
| `error.rs` | the error of nearly every function: a sentence for the user, and a kind for the code |
| `update/` | looks for a newer version on GitHub; `install.rs` downloads it, checks the signature and installs it |

Some Dutch in the code is meant to be there: template and parameter names of the Dutch Wikipedia, edit summaries for it, words that signal an outdated sentence, and example text in the tests.
