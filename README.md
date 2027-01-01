<img src="brand/logo.svg" width="96" alt="">

# WikiManitas

**handy tools for Wikipedia editors**

Edit many Wikipedia pages in a row, fight vandalism, repair links and fill in Wikidata, in one app. An alternative to AutoWikiBrowser in which you see and approve every change before it is saved, unless you choose to save automatically.
Runs on Windows, macOS, Linux and Android.

**[Download the latest version](https://github.com/Smile4ever/WikiManitas/releases/latest)**

![Reviewing a proposed edit in WikiManitas](docs/screenshots/review.png)

Everything WikiManitas can do is listed in [docs/features.md](docs/features.md); what changed per version is in the [changelog](CHANGELOG.md).
How to do it, step by step, is in the [manual](docs/manual/index.md).
Want to work on WikiManitas itself? See [docs/development.md](docs/development.md).

> **Early version:** its maker has published almost 1,000 edits with WikiManitas, but few others have used it yet. Start in test mode, then publish one small edit and check it.

## Installing

Open the [latest release](https://github.com/Smile4ever/WikiManitas/releases/latest) and, under *Assets*, choose the file for your system:

- **Windows:** the installer, `.exe`
- **macOS:** `.dmg`
- **Linux:** `.deb`, `.rpm` or `.AppImage`
- **Android:** `.apk`

The package for macOS sometimes follows a few hours after the others. Not there yet? Take it from the [release before](https://github.com/Smile4ever/WikiManitas/releases). You can also [build WikiManitas yourself](docs/development.md#building).

The packages aren't signed. On Windows, SmartScreen may ask once (*More info › Run anyway*); on macOS, allow the app in *System Settings › Privacy & Security*.

- **Windows 10 and 11** normally already have the WebView2 runtime that WikiManitas uses for its window.
- **macOS** uses its own WebKit.
- **Linux** needs WebKitGTK 4.1 (`libwebkit2gtk-4.1-0` on Debian and Ubuntu; it comes with the `.deb`).
- **Android:** open the `.apk` on your phone or tablet, and allow your browser or file manager to install apps when Android asks. [Some parts](docs/features.md#on-android) only work on a computer.

## The first time

WikiManitas starts with four short steps. You can skip the account and AI, and try everything without them.

1. **Language.**
2. **Log in to Wikipedia.** WikiManitas opens *Special:BotPasswords* for you; make a bot password there and enter it. If you have a bot, add that account too: then bot edits go out under the bot, and single pages, reverts and messages under your own name. The button at the top right shows who you are logged in as. Its menu has your own pages, and takes you to the settings to switch accounts.
3. **AI, if you want it.** Free to start: install [GitHub Copilot CLI](https://github.com/features/copilot/cli) and log in with `copilot login` (every Copilot plan, also the free one), or connect to [OpenRouter](https://openrouter.ai) with your browser, which has free models and needs no installation, or use a model on your own computer with [Ollama](https://ollama.com). With a paid subscription: install [Claude Code](https://claude.com/claude-code) and log in there with `claude auth login`, or install [Codex](https://developers.openai.com/codex/cli) and log in with `codex login` (ChatGPT Plus or higher). Or enter your own API key from Anthropic or OpenAI. Then choose a model.
4. **Test mode or publishing.** Test mode publishes nothing. Switch at any time with the button at the top right.

After that it asks what you want to do; each part opens in a tab. Later, the start screen also lists the tasks and pages you can continue with.

Passwords and keys are kept in your system's own keychain, not in WikiManitas's files. WikiManitas never sees your Claude login.

![The start screen](docs/screenshots/start.png)

## Using it

F1 shows the shortcuts of the screen you are in. Ctrl+T opens a new tab. Ctrl+P goes to any tab, task, setting or page. Drag tabs to reorder them; right-click one to refresh, duplicate or close it, or to put all tabs in a column at the side.

### Tasks

You work in tasks: a list of pages with the edits you want to make to them. *Tasks* opens with all of them; make a new one or continue with an old one.

1. *List*: collect pages from a category, a search, a template, your watchlist, Wikidata, Quarry, a problem list on a wiki page, a database dump and more. Or paste titles.
2. *Edits*: find and replace, categories, templates, files, dead links, clean-up, or an instruction for the AI.
3. *Run*: start the task yourself, or have it start by itself at set times.
4. *Review*: approve, change or reject each proposal. Your unfinished changes are kept when you close the app.

Everything you published is in the *Log*, with a button to revert it.

**Coming from AutoWikiBrowser?** Import your settings file or your list of typo rules. Rules, advanced rules, categories, files, skips, the summary and the list of pages are taken over. Modules in C# or Visual Basic run too, once you have read them and turned them on. Plug-ins are not loaded, but the app has its own version of what they do. [Compare the two](docs/manual/compared-with-autowikibrowser.md).

### Fighting vandalism

Recent changes are sorted by Wikimedia's risk score, which is often wrong: you decide. Reverting undoes all consecutive changes by that user, and only works if nobody edited the page in between. Afterwards you can write the user a message.

![Fighting vandalism](docs/screenshots/vandalism.png)

### Watchlist

See what changed on the pages you follow since your last visit, with the difference and a preview, and read your notifications. If you want, the AI puts what you should check first at the top.

![The watchlist](docs/screenshots/watchlist.png)

### Links

WikiManitas finds dead links and archived versions itself, or opens InternetArchiveBot with your pages filled in. InternetArchiveBot saves without a proposal, so it isn't available in test mode.

### Articles

- *Edit a single page*: an editor with difference and preview, and buttons for templates, Wikidata, clean-up, dead links and AI.
- *Assess and improve articles*: finds what an article lacks and helps you solve it point by point, with the points next to the text. It gives no marks and checks no facts.
- *New article*: write it yourself, with an AI chat, or from a translation, all in one text. The AI only cites sources in your list. It can add one itself, after the app has read the page.

### Wikidata

Compare an infobox with Wikidata and choose, for each field, which side to change. A new statement needs a source, which you pick from the article's footnotes. If someone changed the item in the meantime, nothing is overwritten.

![Comparing an infobox with Wikidata](docs/screenshots/wikidata.png)

Or open a whole item, and change its names, statements, sources and links.

![A whole item: its names in several languages, and its statements](docs/screenshots/item.png)

### Other wikis

WikiManitas works on every Wikimedia wiki. It starts on the English Wikipedia: choose a wiki per tab, or another default wiki in Settings. Corrections, citation templates, dead links, edit summaries, translations and labels on Wikidata follow the language and the customs of that wiki. The app knows those of 14 big Wikipedias, and learns those of any other wiki from fifty of its articles. What it is not sure of, it leaves out.

Tasks on another wiki are only saved once you confirm that your bot has permission there.

### AI-generated text

You are responsible for what you publish, also when AI proposed it. Check the rules of your wiki first: many have rules about AI-generated text, and such articles may be deleted.

## New versions

Once a day WikiManitas looks on GitHub for a newer version. On Windows, on macOS and with the AppImage for Linux it downloads that version and installs it when you close the app. With a `.deb` or `.rpm` and on Android it only tells you about it. You can switch both off in *Settings › About WikiManitas*.

## Where WikiManitas keeps its files

Your tasks, drafts and log are in one database, `wikimanitas.db`, in the folder `org.itsafeature.WikiManitas`:

- **Windows:** `%APPDATA%`
- **macOS:** `~/Library/Application Support`
- **Linux:** `~/.local/share`

On Android they are in the private storage of the app; removing the app removes them.

## Language

The interface is in English, Dutch, German, Chinese, Hindi, Spanish, Arabic, French, Bengali, Portuguese, Indonesian, Urdu, Russian, Japanese, Italian, Swedish, Polish, Ukrainian, Vietnamese or Persian, and follows your system at first. Except for the Dutch, the texts were translated by AI and not yet checked by native speakers. Corrections are welcome: see [Translations](docs/development.md#translations).

## Licence

WikiManitas is licensed under the GNU GPL v3 or later (see [LICENSE](LICENSE)).

WikiManitas is an independent project, not affiliated with or endorsed by the Wikimedia Foundation, Anthropic or OpenAI.
