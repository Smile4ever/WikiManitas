# Changelog

What changed in each version of WikiManitas. The newest version is at the top.
Everything WikiManitas can do now is listed in [docs/features.md](docs/features.md).

## 0.17.1 (not released yet)

### Fixed

- Fighting vandalism: a temporary account, such as ~2026-77, no longer shows "Account since" next to "without account".
- Comparing an infobox with Wikidata: the fields "built", "year_built", "opened" and "opening_date" count again on wikis other than the Dutch Wikipedia.

## 0.17.0 (2026-12-25)

### Added

- The title of the window shows the tab you are working in, such as "Coffee – WikiManitas". You also see it in the taskbar.
- AI chat: a tab where you ask the AI about articles, talk pages, users, changes and guidelines. It looks things up on the wiki itself, and you see what it looked at.
- In AI chat and with "Ask AI" in the editor, the AI can propose a message or a reply on a talk page, a page to edit, or a list for a task. You can change the text, and nothing happens until you click.
- "Ask AI" in Fighting vandalism starts a conversation about that change.
- "Stop" ends a question to the AI that takes too long.
- "No AI" in the settings hides everything that uses AI. Nothing is sent to an AI service then.
- What plug-ins of AutoWikiBrowser do is now built in, also for plug-ins that no longer work there:
  - "Links to a site" removes links to a site, with the footnotes, list items and sections that are only about them (Delinker). Its settings come along with an AWB settings file.
  - "Table of your own (CSV)" as a source, with the other columns in your edits through `%%csv:column%%` (CSVLoader).
  - "Pages with likely spelling mistakes" as a source: searches the wiki for words from a spelling list (TypoScan).
  - The template action "Add template if missing", which also knows the banner shell on talk pages (Kingbotk).
  - `%%class%%` in a template action on a talk page gives the class of the article, if that is certain. `%%class:estimate%%` also uses an estimate by Wikimedia on the English Wikipedia, which you check yourself.
  - `%%param:name%%` in a template action gives the value of another parameter, and a template can have several names (TheTemplator).
  - Replacing categories accepts lines pasted from a discussion page (CFD), and rule files of Fronds can be imported.
  - Lists can have up to a million pages, and categories up to 100 levels (NoLimits).
- The manual compares WikiManitas and AutoWikiBrowser in tables.
- Data from Quarry also works when removing or replacing categories, for files and in the edit summary.

### Every part works on every wiki

WikiManitas was made for the Dutch Wikipedia. Now every part works on every Wikimedia wiki, in its language and with its templates. The app knows the customs of 14 Wikipedias (English, Dutch, German, French, Spanish, Italian, Portuguese, Polish, Swedish, Russian, Japanese, Chinese, Arabic and Indonesian); any other wiki it learns.

- The app learns the customs of a wiki it does not know: the names of namespaces, the list of footnotes and its heading, dates, numbers, dashes and the citation template. It counts in fifty articles, and leaves out what they do not agree on. You see the result in "Settings", under "Publish".
- The app itself in five more languages: Swedish, Polish, Ukrainian, Vietnamese and Persian. That makes twenty. The texts were translated by AI; corrections by native speakers are welcome.
- Edit summaries in 36 more languages, from Ukrainian and Catalan to Hindi, Thai, Georgian and Esperanto. A wiki in a language close to one of them gets that one.
- For any other language, write the edit summaries yourself or let the AI translate them: "Settings", under "Publish". You can improve those of the app there too.
- Report a problem: a button next to an error, and in "Settings" under "About WikiManitas", opens a report on GitHub with the message and the version filled in. You read it before you send it.
- Translate between the languages of Wikivoyage, Wikibooks, Wikinews, Wikiquote, Wikisource, Wikiversity and Wiktionary too.
- German Wikipedia: the app asks for the import of the history of your source, sees when it is there, puts your translation on top of it and moves that page to the articles.
- Choose your default wiki in "Settings", under "General". Open tabs stay on their own wiki.
- More wikis: mediawiki.org, Outreach, Wikimania and the wikis of the chapters. A page that you open from the browser adds its wiki to your list.
- Write a new article on any wiki, and translate into its language: links, categories, images, dates, footnotes and citation templates are converted, and the attribution follows the rules of that wiki.
- Assess articles and look for outdated sentences on any wiki. Each wiki has its own categories and signal words.
- Find and repair dead links on any wiki, with its own citation templates. Skipping disambiguation pages works everywhere too.
- The standard corrections follow the habits of the wiki. A correction that may not be wanted there is not offered.
- Wikidata: labels, descriptions, new items and comparing an infobox in the language of the wiki.
- Edit summaries, the message after a revert and image links are in the language of the wiki. "Ask for a block" goes to the right page on 17 Wikipedias and Commons.
- The button for a new message looks at the wikis of all open tabs.
- Fixed: "Link from other articles" after publishing a new article did not work.

### English comes first

- A new installation starts on the English Wikipedia, with English signal words and English templates to skip. If you already used WikiManitas, your settings stay as they are.
- What an edit does is now shown in English in the review screen. Edit summaries on the wiki stay in the language of that wiki.
- The examples in the English manual are in English.

### Fixed

- Modules with `// reference: …\WikiFunctions.dll` work again. AutoWikiBrowser is a 32-bit program, and the app used 64 bits.
- Those modules also know the names of namespaces on the wiki of the task, such as `[[Categorie:…]]`.

Found by running every correction and check on 500 real articles, and by reading the code again:

- Translating an article: the citation templates get the parameters that the Dutch Wikipedia knows (`tijdschrift`, `nummer`, `dodeurl=ja`), and leave out those a template does not have. `{{convert|5,000|km}}` and `{{convert|5|to|10|km}}` keep their numbers.
- Assessing an article sees `{{Twijfel}}` and `{{Verouderd}}` again.
- "Check text" no longer complains about bold text that the wiki shows as intended, a year after an ISBN, a link title with brackets, `{{!}}`, subpages, or missing categories on a wiki that calls them something else.
- A link to a template, such as `[[Sjabloon:X]]`, is no longer taken for a link to the article X.
- Sort keys that start with a space keep it: that space puts a page at the front of the category. Removing a duplicate category keeps a sort key that only the second one has.
- Categories with a comment behind them stay in their place, and stub templates stay below the categories, as the English Wikipedia wants.
- Adding an archive link to `{{Citeer web}}` that ends with another template no longer breaks that template.
- A `|` in a comment or in `<nowiki>` no longer counts as a new parameter of a template.
- Edit summaries on other wikis no longer contain Dutch words when a rule removes or adds text.
- Replacing `<references />` no longer warns that a footnote disappeared.
- Pasted addresses such as `…/wiki/London?action=edit` and `index.php?title=London` give the title of the page. "london" and "London" in one list both work, and so does "categorie:" in lower case.
- Pages with `{{bots|allow=none}}` or `{{In use|…}}` are left alone, and redirects are recognized in 30 more languages.
- The edit summary for ticking off pages on a problem list is proper Dutch again ("1 afgehandelde pagina doorgestreept").
- English messages say "1 page" instead of "1 pages".
- Searching in a list or in the log finds "École" when you type "école".
- In a preview on another wiki, links to files and special pages open in the browser, whatever they are called there.
- Opening a page that has `{{In use}}` warns that somebody else is working on it, on every wiki.
- Links to categories and sister projects on a wish list are no longer offered as articles to translate.
- Wikidata: dates before the year 1000 are put in the right order, a preferred "unknown" replaces older values, and items whose name is the same in every language show that name.
- "Apply the rules again" on a page fills in the data from Wikidata or Quarry, instead of putting `%%wikidata:P18%%` in the text.
- An edit of the AI without a reason no longer puts "AI-wijziging" in the edit summary.
- Publishing a translation right after typing includes the last words you typed.
- Warnings about an outdated sentence, and why a rule would skip a page, appear in the language of the app.
- Fighting vandalism: the summary is no longer Dutch when your default wiki is in another language.
- Undoing or restoring an old version says so when that version cannot be fetched.
- The template form offers the flag and the building year from Wikidata again for `vlag` and `gebouwd`.
- Sources in an old character set are read correctly, so a quote with accents or curly quotes is found. Pages that are one big form, such as many government sites, are no longer empty for the AI.
- You can write and publish an article with a colon in its title, such as "Alien: Covenant".
- Adding a translated section to an article with a bare `{{Appendix}}` no longer breaks that template.
- `<references />` in a sentence no longer gives a warning about a footnote that is not closed.
- The choices for a disambiguation page skip icons and pages on other wikis, and show the article behind them.
- When a parameter is in a template twice, the template form and the template actions of a task change the one that the wiki uses: the last one. "Remove parameter" removes both.
- "Spaces in templates" keeps = signs lined up when one line has no space behind the `|`.
- Footnotes with a `/` in their name are found by "Footnote", the archive links and the sources for Wikidata.
- Replacing a category by itself with another capital no longer removes it.
- Searching for outdated sentences goes on with the next category when one cannot be fetched.
- In a search in a dump, "start at" also works without the capital or with underscores.
- When Wikidata does not answer, a task that uses its data stops and the pages keep waiting. Before, they were skipped as if there was no data.
- A task no longer gets the name of a source that gave an error.
- Spelling rules with a `>` in the pattern, such as `(?<name>…)`, are read from a list. Before, they were left out.
- Lists and rules from a file, and titles from a web page, keep their accents when they are not in UTF-8, such as a list from Excel.
- Links to Commons, Wiktionary and languages such as `zh-yue` are no longer taken for the page to work on in a problem list, or for a choice on a disambiguation page.
- A title that starts with a dash, such as "-30-", keeps it.
- "Footnote" no longer refers to a footnote that belongs to a group: the wiki then showed an error.
- Translating turns dates such as "Sept. 5, 2010" and "5 de mayo de 2010" in citation templates into 2010-09-05 and 2010-05-05 too.
- A new Wikidata item for a title with brackets in the middle gets the whole title as its label.
- Adding an archive link replaces an empty `archiefurl` or a `dodeurl=nee` that is there already, instead of adding a second one.
- The sort key `%%key%%` of "Louis XIV" is no longer "XIV, Louis".
- A date before our era in an infobox, such as "753 v.Chr.", is no longer offered to Wikidata as the year 753.
- Wikidata: an identifier such as 12 no longer counts as the same as 1234, and names with a | in them stay whole.
- A new article that already has a list of footnotes does not get a second one.
- Wiktionary: "polish" and "Polish" are different pages when you check a text, open a link, make a page or use Quarry.
- "Check text" looks again at pages that did not exist earlier.
- Filling in a template: a value with an = in a parameter without a name is no longer taken for a name, the parameters after it keep their place, and a template of the same name inside it stays as it is.
- Filling in a template puts it in the right place when you typed elsewhere in the text in the meantime.
- The first title of a list from the web is also read when the file starts with a byte order mark.
- On the French, German, Polish, Russian, Japanese and other Wikipedias, footnotes are no longer moved behind the full stop and years keep their hyphen where that is the custom. Those corrections are only offered on wikis that want them.
- `{{SORTIERUNG:…}}`, `{{CLEFDETRI:…}}` and the names of `DEFAULTSORT` in other large languages are recognized everywhere.
- German Wikipedia: `{{Personendaten}}` stays below the categories, also when a category is added.
- Shortening links takes into account which letters each language glues to a link, such as `ß` in German and `ç` in French.
- "Check text" knows the names of files, categories, user pages, dead link templates and footnote lists on the German and French Wikipedia.
- Pages with `{{In Bearbeitung}}`, `{{En travaux}}` or `{{En cours}}` are left alone, just like `{{In use}}`.
- A new category is placed after the comment behind the last category, not between the two.
- Links that point to a disambiguation page on purpose, such as `[[Mercury (disambiguation)]]` or `[[Merkur (Begriffsklärung)]]`, are no longer reported on other wikis, and `Datei:` or `Fichier:` is no longer offered as a meaning.
- "Already marked with a dead link" also finds pages on the German and French Wikipedia.
- `[[WP:…]]` opens in the app, instead of being taken for a link to another wiki.
- After a revert on the English, German or French Wikipedia, the message to the author starts in that language.
- Evening out spaces in templates keeps the `=` signs lined up when a few names are too long for the column.
- "Check text" no longer reports footnotes inside `<references>…</references>`, or a missing category on a disambiguation page.
- Translating from German or French: layout words of images (`vignette`, `droite`, `hochkant`) and `Datei:` in galleries work on the Dutch Wikipedia, and sources keep their magazine, web address (`Online`, `lire en ligne`) and full date. An address with an archive link is no longer called dead when the source says nothing about it.
- Translating: footnotes that are written in the list of footnotes itself are kept, and are no longer shown twice.
- Translating: dates, centuries, measures, quotations, footnotes and links that the English, German or French Wikipedia writes with a template (`{{date|18|9|2002}}`, `{{s-|XIX}}`, `{{unité|35|km}}`, `{{sfn|…}}`) stay in the sentence. Before, the text lost them.
- Translating: `{{Citation}}`, `{{Cite press release}}` and other sources are converted too, and a footnote that was written in a dropped infobox moves to its first use.
- "Check text" no longer calls `03.04.2020` a date that can be read in two ways: with full stops the day comes first.
- Checked on 50 real articles of each of the Spanish, Italian, Portuguese, Polish, Swedish, Russian, Japanese, Chinese, Arabic and Indonesian Wikipedia:
  - Stub templates stay above the categories where that is the custom.
  - "Check text" knows the names of files, categories, user pages, disambiguation pages, footnote lists and dead link templates there.
  - Translating an article from those languages keeps the sources, with their title, author, date and archive, footnotes made with `{{#tag:ref}}` or `{{r}}`, and the layout words of images.
  - The message after a revert also starts in Spanish, Italian or Portuguese, and "Already marked with a dead link" also works in Spanish, Portuguese and Russian.
- Links to archive.md, archive.li, archive.vn, archive.fo and WebCite count as archived.
- "Check text" counts images on wikis in every language.
- Questions such as "Yes, remove", with the explanation before them, and how long a page is protected were always in English. They are now in the language of the app.
- Wrong translations corrected: Portuguese mixed two variants and two ways to address you, and Arabic, Italian, Japanese, Chinese, Dutch and other languages used more than one word or style for the same thing.
- Showing more images, and assessing "london" and "London" at once, no longer lists the same one twice.
- A new article about "Boom (plant)" starts with '''Boom''', and a category is added even if another one starts with the same word.

## 0.16.0 (2026-12-24)

### Added

- Extensions: small programs by others that add buttons and checks to the editor. They propose, and you decide; they cannot publish, log in or reach the internet. Not on Android. [How it works](docs/manual/settings.md#extensions), and [how to write one](docs/writing-extensions.md).

### Fixed

- One changed word in a very long paragraph no longer marks the whole paragraph as changed. Differences on large pages also show sooner.
- Searching for an item of Wikidata no longer fails while Wikidata lags behind, which can last for hours. Edits on Wikidata do not wait for that either.
- Searching for images on Wikimedia Commons uses your account, so that it is refused less often, and tries again when the search is too busy.
- "Check text" counts every footnote; those without a name were left out.
- When a wiki refuses an edit, the app says why, for example that it wants a captcha.

## 0.15.0 (2026-12-24)

### Added

- A whole item of Wikidata in the app: labels, descriptions and other names in every language, statements with qualifiers, sources and rank, and the pages on wikis. [How it works](docs/manual/wikidata.md#opening-a-whole-item).
- Open a page from your browser: an address such as `wikimanitas://open?url=…` opens that page in the editor, also when the app is open already. For Windows, macOS, and the `.deb` and `.rpm` for Linux. [How it works](docs/manual/start-screen-and-tabs.md#opening-a-page-from-your-browser).

### Changed

- All translations were read again from start to end, and about 1,200 texts improved: wrong meanings, the words Wikipedia itself uses, and one word for one thing. Corrections by native speakers stay welcome.
- Dates for Wikidata can be typed as 1950-05-03, or in words in seven languages.

### Fixed

- A number for Wikidata such as 265,086 is no longer taken for 265 and a bit. The app asks what you mean.
- When the connection was lost just after Wikipedia saved your edit, publishing again said that somebody else had changed the page. Now the app sees that your edit is there.
- Searching on the review screen looks through the whole list, also when it is longer than 500 pages.
- In an item of Wikidata, opening a second statement no longer throws away what you typed in the first.
- When a new article could not be saved in the app, it tries again.
- The corrections for doubled words and for external links are done after one time, also with three or more in a row.
- All messages are translated into every language. Before, nearly 300 rarer ones only had a Dutch translation.
- A name that Wikidata has once for all languages counts as a label. Before, such an item seemed to have no Dutch label.

## 0.14.0 (2026-12-24)

### Added

- New versions install themselves: the app downloads one in the background and installs it when you close the app, or right away with "Restart now". Only a version signed with the key of the project is accepted. For Windows, macOS and the AppImage for Linux; you can turn it off. Version 0.14.0 itself you still download by hand.
- AI through the API of OpenAI, with the models behind ChatGPT and your own key.
- Make a list with Google, Bing or DuckDuckGo.
- C# modules for AutoWikiBrowser can use the most common functions of AWB itself, without AWB. [Which modules work](docs/manual/coming-from-autowikibrowser.md#modules).
- The interface in Japanese and Italian.
- "Ask AI" in the editor knows the latest edits to the page, so you can ask whether the last user removed something that should have stayed.

### Changed

- "Go to", accounts, test mode and new messages float over the screen instead of pushing everything down. With the tabs at the side, "Go to" no longer repeats them, but starts with unfinished work and the parts of the app.
- The start screen uses the room in a wide window.

### Fixed

- The line under the name on the start screen is translated too.

### Under the hood

- The Rust code is split into smaller files with clearer names. [docs/architecture.md](docs/architecture.md) explains how it fits together.

## 0.13.1 (2026-12-24)

### Added

- The interface in Russian.

### Fixed

- Translating: what could not be carried over from the source is now called that, instead of "Not accepted".

## 0.13.0 (2026-12-24)

### Added

- An app for Android phones and tablets (`.apk`), with the same parts as on a computer. AI works there with your own Anthropic API key. [What is different on Android](docs/features.md#on-android).
- The interface in German.
- A detailed [manual](docs/manual/index.md), with recipes for find and replace. Also [in Dutch](docs/handleiding/index.md).
- Colours in the editor: templates, links, footnotes, headings and comments each have their own. Everything you search for is marked, and so are mistakes in the markup. Turn it off in *Settings*, under General.
- Read the titles for a list from a text file.
- Colours and suggestions also in the texts you translate.
- *History* of a page inside the app (letter H): see what each edit changed, compare a version with your text, undo one edit even when others came after it, or put an older version back in the editor. Nothing is published until you do so.
- *Edit a single page* lists the pages you published last.
- An article that can't be assessed can be taken off the list, or started if it doesn't exist yet.
- *On other pages too*, next to *Replace all*: makes a task for bot edits from what you replaced in one page, with a search for the other pages.
- Special characters above the text, and in *Check text* the number of words, links, footnotes, images and categories.
- Six new standard corrections, also in *Clean up markup*: broken web addresses, full Wikipedia addresses, ISBN, `<b>` and `<i>`, character codes such as `&eacute;`, and links with `_` or `%C3%A9`.
- *Vandalism*: a change that somebody else edited after can be taken out of the newest text in the editor.
- A dot on the tab of a page with changes you did not publish yet, and a link to the talk page.
- *Image*, above the text you edit: search Wikimedia Commons, look at the results with author and licence, and insert an image with its caption, or only the file name for an infobox.
- Buttons for bold, italics and a link above the text.
- Type `[[` or `{{` and the start of a title in the editor, and the app suggests existing pages, categories or templates. Choose with the arrow keys and Enter or Tab; it also closes the link.
- *Preview beside the text*, for a single page on a wide screen: it follows while you type.
- *Find and replace* in the editor can use a regular expression, with $1 for a group, and can be case sensitive.
- *Log*: see which of your edits somebody else undid, so that you notice when a rule or a bot task does not go down well.
- *Check text*, above the text you edit: mistakes in the markup while you type (brackets, footnotes, headings, ISBNs, parameters that are given twice), categories, files and templates that do not exist, links to disambiguation pages with the possible meanings, links to missing pages, and pages that are linked more than once. One click shows the place.
- Bot edits: get the redirects to a page, or the pages that use a file.
- *Footnote*, above the text you edit: give only the web address, DOI, ISBN or PMID of a source, and the app looks up title, author and date and fills in the citation template of your wiki. A source that is already in the text gets a short reference. Footnotes that are only an address can be completed all at once. Also with Ctrl+Shift+K.
- The start screen shows what you can continue with: tasks and outdated sentences with proposals to review, and pages, articles and translations you did not publish yet.
- Welcome screens for language, logging in, AI and test mode.
- The top of the window shows which account you are logged in with. Add accounts, and switch or log out there.
- Tabs in a column at the side: right-click a tab, or turn it on in *Settings*. Long names get two lines there, you can drag the edge of the column to make it wider, and the screens adapt to the room that is left.
- Tabs: drag a tab to another place, or press Ctrl+Shift+Page Up or Page Down. Right-click it to refresh, duplicate or close it (duplicating a task opens the list of tasks, because a task has one tab), to close the others, or to reopen the last one you closed.
- Choose the AI model from a list; its price is filled in for you.
- Settings are divided into sections.
- Right-click a link in the text, or a page in a list, to open it in a new tab or in your browser.
- Right-click a file name, also when it is selected or in an infobox, to open the image in your browser.
- No titles at hand? *Link maintenance*, *Assess articles* and *Wikidata* suggest pages: random, about a subject, from a category, your recent edits, your watchlist, or already marked with a dead link. Bot edits can also start from random articles.
- Bot edits: click the title of a task to rename it, and remove a task from the list of tasks.
- Bot edits: put back the pages you last removed from a list, with their proposals and drafts.
- *Fighting vandalism*: put back a change you marked as all right by mistake.
- *Fighting vandalism*: see the page as readers see it below the difference.
- *Fighting vandalism*: edit the page yourself, or let the AI work out its suggestion in the editor. You choose what to apply and publish.
- *Fighting vandalism*: thank a user for a good edit, or go to the page to ask for a block when more of the user's edits were reverted.
- *Fighting vandalism*: undo your last revert with one click, or an older one from the *Log*.
- *Log*: filter by type.
- Ctrl+S saves your changes in the app, everywhere you edit something: settings, tasks, pages, sentences, articles and translations. It never publishes.
- Clean-up: even out the spaces in templates with one parameter per line.
- Wherever the app asks you to check an address, there is a button to open it: messages about dead links, addresses the AI added, and sources in *New article*, *Outdated sentences* and *Wikidata*. For a dead link without an archived version, a second button searches the Internet Archive.
- An address the AI adds has to exist: the app opens it, and leaves out the edit or the suggested source if there is no page.
- Points about missing footnotes have a button *Find sources with AI*. The AI searches the web and proposes footnotes; the app checks whether the quote it gives is really on the page, and you decide per footnote.
- Previews: click a link to open that page in a new tab of the app. Other websites, files and special pages open in your browser.
- *Ask AI* and the AI instruction in *Bot edits*: ask for an archive link for a source. The AI looks for a copy in the Wayback Machine, and saves the page there if there is none (with your archive.org keys in *Settings*, under *AI*). An archive link that did not come from the Internet Archive is left out.
- *Assess articles*: mark an article that needs no change as *All right*, in the list or in the editor, and go to the next one. *Undo* puts it back.
- *New article* and *Translation*: a *View* button opens the page you published.
- Logging in through the browser (OAuth), on Wikipedia itself, without a bot password. The button appears once WikiManitas is registered with Wikimedia, or when you enter the client ID of your own OAuth app in *Settings*, under *Advanced*. That screen also opens the registration form on Meta-Wiki with most of it filled in.
- *New article*: look for a subject. See which articles do not exist yet on a wish list, such as your own, search another language for articles that have no Dutch version, or list the missing articles with the most links to them.
- Differences: click a change to undo only that one, or ↶ to undo a whole line. Click a line number to edit that line.
- Bot edits: search in the list, remove a title or move it to the front, reverse the order, and replace pages by their talk pages or the other way round.
- Bot edits: get several categories, templates or users at once with `|` between them.
- Bot edits: try your rules on a real page before you start, search in the pages to review, and recalculate all proposals at once.
- Bot edits: put back a proposal you rejected by mistake (Ctrl+Z), and choose from your last reasons for rejecting.
- Bot edits: *Save automatically* publishes proposals without review, up to the number you set. Pages with a warning, a draft or a choice stay for you. It is not available with the AI or for links to disambiguation pages, and in test mode it publishes nothing.
- Find and replace: *Estimate risks with AI*, when you ask for it. The rules are tried on up to 20 pages from your list; the AI says per rule what can go wrong, and can propose a safer rule. The app tries its examples and its proposal before it shows them.
- Bot edits: a mistake in a regular expression is shown while you type.
- Bot edits: what AutoWikiBrowser could do and WikiManitas could not yet. [Compare the two](docs/features.md#compared-with-autowikibrowser).
  - Lists from many more sources: all pages, all redirects, protected pages, pages without links to other languages, pages with a page property, disambiguation pages, new files, users, random redirects, titles, the red or blue links on a page, its categories, files and templates, Check Wikipedia, and the links on any web page. More maintenance lists, and lists in several namespaces at once.
  - Keep or remove the pages in some namespaces, that do not exist or that are redirects; export plain titles or a table; refresh the pages on the wiki.
  - Thirteen new standard corrections, such as broken links and tags, links of a page to itself, footnotes after the full stop, and categories at the end of the page. The ones that not every wiki wants are not part of *Clean up markup*.
  - Rules that work after all other steps, `{{subst:}}` for templates, files in a comment, and more words with `%%`, such as `%%key%%` for the sort key.
  - More reasons to skip a page: only capitals or spaces would change, find and replace did nothing, the page has no links. Conditions can also look at the result.
  - Create pages that do not exist yet from the text of the task.
  - *Program*: your own program or script edits each page. WikiManitas never takes a program from a file you import.
  - Modules for AutoWikiBrowser, in C# or Visual Basic. From an imported file they come in switched off, so that you can read them first.
  - *Save automatically* waits when Wikipedia cannot be reached, and goes on by itself.
  - *Database dump*: search by date, size, number of links and words, or find the pages that your task would change.
  - While reviewing: history, logs, what links here, watch, move, delete and protect, and apply the rules again to your own text.
  - After saving automatically, the computer can go to sleep or shut down; it stays awake while a task runs (Windows). A sound when a task has finished, if you turn that on.
  - Start the app with `--task Name`, and `--start` to calculate its proposals.
  - A task that would skip every page, for example because it has no rules yet, says so before you start.
- *Discard changes* in a task puts back what you saved last. Changes you did not save are still there when you come back to the task.
- Protecting a page: choose how long from a list.
- Backups: every day a copy of your tasks, drafts, log and settings. Put one back, or save one elsewhere, in *Settings*, under *Storage*. When the database is damaged, the app now puts back the last good copy instead of not starting.
- *Check text* points out what is worth a look in an article: links to user pages, links in headings, footnotes that are only an address, and more.
- Buttons for strikethrough and lists above the text, and your own saved pieces of text.
- Titles are suggested while you type.
- *Fighting vandalism*: see who made the change: the age of the account, a block, how many recent edits were reverted, and the last subjects on the talk page.
- *Assess articles*: go through the list with the keyboard: arrows, O for all right and B to improve.
- *Outdated sentences*: a link to change the categories it searches.
- *Wikidata*: Enter saves the line and goes to the next one.
- Editors: jump to a section of the text.
- *Link from other articles*, on a page or after publishing a new article: finds articles that mention the title without a link, and makes a task that links the first mention. You check each edit.
- Somebody edited the page while you were working on it? If that was in another place, both edits are put together and you check the result. That also happens when you open an unfinished page again.
- A button in the header when there is a new message on your own talk page.
- Editing one page: put the name of the section you changed in front of the summary, as Wikipedia does.
- *Assess articles*: read the article itself below its points.
- *Assess articles*: a point for articles that no other article links to, with a button to do something about it.
- *Continue to reviewing* calculates the first proposals right away, and the next round starts by itself after your last proposal, unless the task uses the AI.
- Rules: *Only the first hit*, and `*` for any template.
- Import of a whole AWB settings file: also advanced rules with their conditions, categories, files, text to add, skips, the summary and the list of pages. *Import* above the list of tasks makes a new task from it, or from a text file with titles.
- *Go to* (Ctrl+P): type a few letters to jump to a tab, a part of the app, a task, unfinished work, a setting or a page of the wiki.
- Tabs: with many tabs, a list of all of them that you can search. The mouse wheel moves the row of tabs.
- The start screen opens a page directly when you type its title.
- Ctrl+B, Ctrl+I and Ctrl+K make the selected text bold, italic or a link.
- *Settings*, under *Publish*: choose whether pages you edit are added to your watchlist.
- When a long job is done while you work in another program, the button in the taskbar asks for attention.

### Changed

- Find and replace, spelling lists and database dumps are many times faster with a lot of rules or long pages.
- A narrow window shows the list above the page instead of next to it.
- Bot edits: the sources for a list are grouped, and a click on a status such as *Skipped* shows those pages.
- Edit summaries no longer end with "(AI-voorstel, nagekeken door mens)" or "(AI-assisted, reviewed by a human)", also for proposals that were still open.
- Bot edits: removing a task keeps what you published with it in the *Log*, where you can still revert it. It used to disappear with the task.
- F5 or Ctrl+R refreshes the tab. In *Bot edits*, F5 still calculates proposals.
- Messages and progress are now at the bottom of the window, so there is no empty line at the top any more. Errors get a coloured background.
- Switch test mode on or off with the button at the top right.
- Bot edits: a new task is named after where its pages came from, such as "Category: Bridges" or "Gent and 1 more". A task made with *Find dead links* is named after its pages. A name you typed yourself stays.
- Bot edits: each step has a button to the next one, and the review screen says what to do next. *Show* no longer lists statuses without pages, and *Export log* appears once pages have been processed.
- *Bot edits* opens with a list of your tasks, instead of a dropdown inside a task. Each tab holds one task, and a new task or a copy gets its own tab.
- *Fighting vandalism* fetches the recent changes as soon as you open it, and again when you choose another source, number or *Only without account*. AI judgements stay with the changes that are still in the list.
- *Log*: clicking a page opens the page itself; *View change* opens the difference.
- *Ask AI* and *AI suggestion*: the AI no longer changes your text by itself. You see each edit apart, with the reason, and choose whether to apply it. The edit summary only names what you applied.
- Find and replace: Ctrl+F searches for the text you selected, and Escape closes the bar and returns to your text.
- Press Enter in the edit summary to publish the page (in *Bot edits*: to approve it). The *Minor edit* checkbox now comes before the summary.
- After you publish a single page, you see the article itself instead of the difference.
- *Ask AI* is now a conversation: answers appear below your question, with lists and links you can click, and you can refer to earlier questions and answers. It stays until you close the app.
- *Assess articles*: once there are results, the form to choose articles folds away, and the list shows how many points are still open.
- Article links in *Wikidata* open the article instead of its history.
- *Outdated sentences*: an empty list has a button for the next step.
- *Fighting vandalism* shows changes as soon as their risk scores arrive, instead of waiting for all of them.
- Where you choose the pages of a bot task, only tasks with pages waiting are listed, with their number.
- Bot edits: in the steps *List* and *Edits*, parts you don't use are folded, and you see at a glance which ones are in use.
- *Settings*: *Save* only works when something changed.
- Opening a part for which you already have an empty tab goes to that tab.

### Fixed

- Bot edits react faster with lists of thousands of pages.
- `%%title%%` in a regular expression is taken literally, also for a title such as *C++ (language)*, and works in the conditions of a task too.
- Standard corrections leave `<code>`, music scores, maps and chemical formulas alone.
- A laptop that sleeps as soon as its screen goes off stays awake while a task runs (Windows).
- Security: what you send to a wiki, such as a password, no longer follows a redirect to another site; a web address from an article or the AI can no longer lead to your own network by a trick with its name; the window never opens a website by itself. A program is not started with a page title that a command line could run as a command. How to report a problem: [SECURITY.md](SECURITY.md).
- What you typed in the editor is saved in the app before it is published, so nothing is lost when publishing fails.
- In Dutch, messages about one thing no longer use the plural, as in "1 pagina's bekeken".
- Without an internet connection the app says so in plain words, and a bot task stops instead of marking its pages as failed.
- Differences compare a changed paragraph with its earlier version, also when a line was added above it.
- *Show* and searching in a long text now scroll to the right place, also with long paragraphs.
- No more warning about a missing footnote when you removed it yourself. You still get it when the app or the AI removed one.
- On the Dutch Wikipedia, disambiguation pages (with `{{dp}}`) are skipped in *Bot edits*, *Find dead links*, *Assess articles* and *Outdated sentences*. For a bot task you can turn this off under the pages to skip.
- Dead links: sites that refused the connection because of the name the app used are now checked. They were reported as "Not responding" while they worked.
- Previews look like the article on Wikipedia, with its images, infoboxes and colours. Most images were missing.
- Settings you changed but didn't save are still there when you come back from another tab, until you close the app.
- A double click no longer confirms reverting, deleting a task, starting over, logging out, deleting a draft or translation, clearing a section, accepting an AI proposal over your later changes, or making a new Wikidata item.
- A result that arrives after you switched to another tab now ends up in the tab that asked for it, instead of the tab you were looking at.
- Without an account, the app asks you to log in with your Wikipedia account, no longer for a bot name.
- Bot edits: a new task no longer gets a number that is already in use, and renaming an older task no longer throws away its calculated proposals.
- Bot edits and single pages: a failed save stays on the screen until it succeeds or you close the message.
- Test mode: a tested revert no longer removes the edit from the list, and doesn't suggest a message about it.
- Test mode: a text you approved can be changed and approved again.
- *Fighting vandalism*: the suggested message to a user can't be posted while its last sentence is unfinished.
- *Fighting vandalism*: going to the next change after a save no longer takes the cursor out of a field you are typing in.
- *Fighting vandalism*: a page that only one user has edited now shows the change and explains why it can't be reverted, instead of an error.
- *Fighting vandalism*: when somebody was faster, the app now says whether the change is already gone or who edited on, and takes you to the newest change. You can still mark the earlier change as all right, also when you edited the page yourself.
- *Log*: no longer says briefly that you published nothing while it is loading, and explains why you can't revert in test mode.
- Edit summary in the single-page editor: it now describes the end result in one phrase, instead of adding up every step. Undone steps and small clean-ups next to a real change are left out; a summary you typed yourself stays.
- Clean-up: "double word" no longer removes a word that belongs there, as in `[[dorp]]en en`, "de de-escalatie" or "omdat het het grootste is". It now only looks at "de", "een" and "en".
- Differences: added text is no longer underlined, because that looked like underscores in the wikitext.
- Dead links: a domain that is for sale no longer counts as a working link.
- Dead links: when the Internet Archive is out of order, a link is no longer reported as having no archived version.
- *Assess articles*: checking again keeps the points of the AI, and *Improve* keeps the points you ticked off.
- *Assess articles*: dead links count more heavily again.
- *New article* and *Translation*: where to publish and your own edit summary are kept when you switch tabs.
- *Wikidata*: checking again keeps descriptions you typed but did not save, and pages from a task are added to your titles instead of replacing them.
- *Outdated sentences*: the database dump form stays open after an error.
- After publishing, a preview that can't be loaded no longer replaces the message that the page is published.
- Template help on a single page is no longer squeezed to a thin strip, and the question field of the AI chat stays in view.
- Small windows: the text field, page lists and buttons keep enough room in the editor, *Bot edits*, *Fighting vandalism* and *Assess articles*.
- Arabic and Urdu: names in lists are on the right side and cut off at the end.
- Bot edits: edits to a task that you did not save yet are kept when you go to another tab while a task is running.
- When Claude Code gives no answer, the message says why if Claude Code tells it.

## 0.12.0 (2026-12-23)

The first public version. So far it has only been tested against a simulated Wikipedia, Wikidata and Quarry: start in test mode, then publish one small edit first.

### Added

- Bot edits: build a list of pages, choose the edits, and approve, change or reject each proposal.
- Fighting vandalism: recent changes sorted by risk, with an optional explanation by AI.
- Link maintenance: find dead links and archived versions, or open InternetArchiveBot with your list.
- Edit a single page, with template help and Wikidata next to the text.
- Assess and improve articles, write a new article, and translate one from another language.
- Wikidata: link articles, fill in Dutch labels and descriptions, compare an infobox with the item, and add statements with a source.
- Quarry: use the result of a query as a list and its columns in your edits, get ready-made queries per category, and run them in Quarry's own window.
- Problem lists from a wiki page, database dumps, and import of AutoWikiBrowser settings.
- AI through your own Claude Code or your own Anthropic API key. It is optional and only makes proposals.
- Another Wikimedia wiki per tab, and the interface in eleven languages.
- Installers for Windows, macOS (Apple silicon and Intel) and Linux, and a message when a newer version is available.
