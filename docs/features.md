# Features

What WikiManitas can do, by area. How to use it is in the [manual](manual/index.md); changes per version are in the [changelog](../CHANGELOG.md).
Not every part works on every wiki: see [Per wiki](#per-wiki) at the end.

## Tasks

### Managing tasks

- One list with your tasks of every wiki, and when they start by themselves. You see their first pages and how many proposals are waiting for you; each tab holds one task
- A new task is named after where its pages came from; click the title to rename it
- Copy, export, import or remove a task
- While a task runs, you can go on with the others: rename, change or remove them

### Lists

- Random articles, or pages from a category (with subcategories), search, template, links, external link, contributions, title prefix, new pages, recent changes, watchlist or maintenance list; or pasted titles and addresses, or a text file
- All pages or redirects from a title on, protected pages, disambiguation pages, pages without links to other languages or with a page property, new files, users
- What is on a page: its links (all, red or blue), categories, files and templates
- Errors from Check Wikipedia, or the links on any web page, with a pattern if you like
- Several namespaces at once, with their talk pages
- Wikidata: conditions such as `P27=Q145; P18=`, or your own SPARQL query
- Problem list: a wiki page with work to do. The rest of each line is shown while reviewing and goes to the AI; published pages can be ticked off on the wiki page
- Quarry: the latest result of a query or one particular run, with its date, database and size before you use it
  - choose the table and the column with the page; add to the list, or keep or remove the pages in the result
  - the other columns are shown while reviewing, and `%%quarry:column%%` puts their values into your edits
  - runs a query in Quarry's own window: you log in and click there, and the result comes back into the app
  - the AI writes a query from your description, changes it, or repairs it with the error from Quarry; the app checks names and columns, and you run it yourself
  - makes ready-to-run queries per category: without an image or a Wikidata item, short, not edited for years, with a template, with red links or links to disambiguation pages
- PetScan (by PSID or address) and PagePile (by number); items on Wikidata become the pages of your wiki
- A table of your own (CSV): a page on each row, and the other columns in your edits with `%%csv:column%%`
- Pages with likely spelling mistakes: searches the wiki for wrong words from a spelling list
- Database dump (`pages-articles`), without unpacking it first: by text, title, date, size, number of links or words, or only the pages your task would change
- Each source can add to, narrow or shorten the list; compare with another task, sort, split and export
- Put back what you last removed from a list, with proposals and drafts, until you close the app
- Several categories, templates or users at once, with `|` between them
- Keep or remove waiting pages by namespace, or those that do not exist or are redirects
- Export as wiki links, plain titles or a table; refresh the pages on the wiki
- Search in the list, remove a title or move it to the front, reverse the order, and switch between pages and their talk pages

### Edits

- Find and replace, plain or with regular expressions, with conditions, repetition and sub-rules, before or after the other steps; templates, footnotes and links are protected, for the whole task or per rule; links to a web archive stay as they are, unless you choose otherwise; and you see how many hits were skipped for that
- *Ready-made tasks*: fill in two or three fields, and the app makes the task with its list and edits. For a spelling mistake, a web address, a category, a template parameter, an image, articles without a template, dead links, a website that is gone, broken archive links, or links to a disambiguation page
- *Replace a web address*, one of those: enter the old and the new address, and the app finds the articles and writes the rule, also for http or https, with or without www. and a slash at the end
- Categories: add, remove and replace, also from pasted lines of a discussion page
- Links to a site: remove them, with the footnotes, list items and sections that are only about them
- Templates: add where missing (on talk pages too), rename, remove, substitute, and set, rename or remove parameters. `%%wikidata:P569%%` fills in a value from Wikidata, `%%param:name%%` one from another parameter
- Files: replace, remove or put in a comment
- Links to disambiguation pages: choose the right page for each link
- Dead links: add an archived version from the Wayback Machine. If a link that is marked as dead works again, you choose: remove the mark, or find an archived version after all
- 34 standard corrections, for headings, links, tags, web addresses, ISBN, footnotes, citation templates, dates, categories, character codes, spaces and double words. Choose them one by one
- Your own program or script, or a C# or Visual Basic module made for AutoWikiBrowser, for what rules cannot do
- Skip pages by text, template, size, last edit or what the result is; `{{nobots}}` is respected unless you turn that off
- Create pages that do not exist yet
- An instruction for the AI
- Rule sets: keep the rules of a task under a name, add a copy to another task, and share them as a file
- Examples with a rule: "this becomes that" and "this must stay as it is", checked with the real rules while you change any of them
- Have the AI write a rule from your description, on request: the app runs its examples and tries it on up to 20 pages from the list before you take it over
- Estimate the risks of your rules with the AI, on request: tried on up to 20 pages from the list, with the changes that are wrong, an example of what can go wrong, and a safer rule if there is one
- Try the rules on a real page before you start; a mistake in a regular expression shows while you type
- AutoWikiBrowser: import of a settings file (rules, advanced rules with their conditions, categories, files, text to add, skips, summary and the list of pages) and of `<Typo>` rules; `$1`, `${name}`, `%%title%%`, `%%pagename%%`, `%%fullpagename%%`, `%%namespace%%`, `%%basepagename%%`, `%%subpagename%%`, `%%key%%`, `%%server%%` and more work

### Reviewing

- Difference, preview and edit summary for each proposal; approve, change or reject with the mouse or the keyboard
- Undo one change or one line of a proposal by clicking it in the difference
- Publish one page with your own account instead of the bot
- Choose which pages you see, such as those to review and the published ones together
- Show only the pages that a certain rule, correction or other part changed
- Group identical changes: judge the same change once, and approve or reject it for all its pages. Pages with a warning, a draft or an edit by the AI stay for you to review one by one
- Put back a proposal you rejected by mistake
- Search in the pages to review, and recalculate all proposals at once
- The next round of proposals starts by itself when you have handled the last one (not with the AI)
- Save automatically, without review: only for rules and corrections, not with the AI or disambiguation pages. Pages with a warning stay for you to review. If Wikipedia cannot be reached, the app waits and goes on by itself
- A trial before saving automatically: some pages chosen at random to review, and then how many were right at once
- Saving automatically stops when others undo several edits of the task, also for a scheduled task, until you have looked at them
- After saving automatically: put the computer to sleep or shut it down, with a minute to cancel
- Several pages at the same time with the AI or dead links
- Pause a running task before its next page, and go on later
- See how far a task is, as a percentage: in the task, in the title of the window, on the button in the taskbar and, for a scheduled task, on its tab
- A notification when a task has finished while you are in another program (can be switched off), and a sound if you want
- The computer and the screen stay on while a task runs, on Windows, macOS and Linux (can be switched off)
- History, logs and what links here; watch, move, delete or protect the page
- Edit the text yourself and apply the rules again
- Drafts are kept when you switch pages or close the app
- Closing the app while something is still running asks first, and says what would stop
- When there is nothing to review, the screen says what the next step is
- *Insight* shows per rule how often you approved, changed, rejected or reverted it
- Your reasons for rejecting go to the AI as examples (can be turned off per task)
- Revert one page, or everything a task published
- *Run*: any task can start by itself, such as find and replace, replacing a web address, improving articles with AI (you choose the parts), dead links, software versions on Wikidata, an instruction of your own, or a script: every day, on certain days, every so many hours or once, or right away with "Start now". The pages come from a category, a search, Quarry, PetScan, PagePile and more. With progress, results per page and earlier runs. The edits wait for you, or are published by themselves with an approved bot account
- Start the app with `--task Name` (and `--start`) from a shortcut or a schedule
- Open a page from the browser with a `wikimanitas://open?url=…` address

### Compared with AutoWikiBrowser

WikiManitas does nearly everything AutoWikiBrowser does with a list of pages, and reads its settings files and modules. It has its own version of what the plug-ins do. Not there: wikis outside Wikimedia, automatic tags, and fixes for templates of the English Wikipedia.

[The differences in tables](manual/compared-with-autowikibrowser.md)

## Vandalism

- Recent changes of all articles or your watchlist, sorted by Wikimedia's risk score; fetched when you open the tab or choose another source, and can be updated every minute
- About the user: age of the account, a block, how many recent edits were reverted and the last subjects on the talk page
- Optional explanation by the AI, and a conversation about the change
- Reverting covers all consecutive changes by the same user, and only works if nothing changed in between
- If others edited the page after the change, take only that change out in the editor
- Undo your last revert right away, or an older one from the *Log*
- Put back a change you marked as all right by mistake
- A message to the user, which you read and send yourself
- Edit the page instead of reverting it; when the AI suggests a correction, one click has it worked out in the editor, where you choose what to apply and publish it
- Thank a user for a good edit, with Wikipedia's own thanks. The app remembers which edits you thanked for
- On 17 Wikipedias and Commons: a link to the page to ask for a block, when several of the user's last edits were reverted
- A warning when you already reverted the page within 24 hours
- Patrol changes on wikis that work with that, and show only what is not patrolled yet
- Filters: new accounts, change tags, large removals or additions, and the pages in a category. You see how many changes they hide
- Look through all recent edits by one user, across pages: which are still the latest version and which were reverted. You decide about each one

## Watchlist

- What changed on the pages you follow since your last visit, as one difference, also after several edits
- The changes on all your wikis in one list, with the wiki next to each page; a wiki that does not answer is named and does not hold up the rest
- Mark pages as seen, one by one or all at once; Wikipedia remembers it too
- Your notifications, with the edit they are about; mark them as read
- The AI sorts what you have not seen: check first, worth a look, or routine; mark all the routine changes as seen at once
- The AI ticks the pages that do not belong to what you want to keep following; you decide what goes
- Search everything you follow, add a page or take several off at once
- The start screen shows how much is new

## Links

- Checks links in citation templates and, if you want, plain links and bare footnotes. For a site that doesn't answer, it proposes an archived version that you check first
- Recognizes domains that are for sale, and only adds an archived version from around the access date
- Suggests pages with the wiki's template or category for dead links, also about one subject; with links to a website; linked from a work list; and on the Dutch Wikipedia from the WikiProject Linkonderhoud
- Removes the mark for a dead link when it adds the archived version, and tells you when a marked link responds again
- Other suggestions when you have no titles: random, about a subject, from a category, your recent edits or your watchlist
- InternetArchiveBot in a tab, with the titles filled in; afterwards, see which pages changed

## Editing one page

- Editor with find and replace, a list of sections to jump to, difference and preview; Ctrl+Z also undoes what a tool did, and Ctrl+S saves your draft without publishing
- Colours for templates, links, footnotes, headings and comments; search results and mistakes are marked in the text
- Suggests existing titles while you type a link or a template
- *Visual editor*: the visual editor of the wiki itself, with your unpublished text; what you do there comes back in your draft, and you publish in the app
- *Edit one section*: only that section in the text field, while the draft, the checks and publishing keep working with the whole page
- *Table*: a table as a grid, with rows, columns, headers, a caption and sorting; paste cells from a spreadsheet; what you don't change stays the same to the letter
- Turn a replacement in one page into a task for all pages with the same mistake
- Special characters, lists, your signature and markup for quotes, comments and small text, and your own saved pieces of text
- Preview beside the text that follows while you type, also for a new article
- *History*: what each edit changed, any version compared with your text, one edit undone (also when others came after it) or an older version put back in the editor
- *Check text*: counts mistakes in the markup while you type, and finds missing categories, files and templates, links to disambiguation pages (choose the meaning right there), red links and repeated links
- *Image*: search Wikimedia Commons and insert the image with a caption, or only its name for an infobox
- *Footnote*: give a web address, DOI, ISBN or PMID and the app looks up the source and fills in the citation template your wiki prescribes. A source already in the text gets a short reference, and footnotes that are only an address can be completed all at once. Footnotes with the same content can be merged into one
- *Template*: fill in parameters with explanation, required fields and choices from TemplateData, or the names from the template's code
- *Wikidata*, *Clean up markup*, *Repair dead links* and *Ask AI*
- Points for *Wikify* when you open an article, without AI: hardly any links, HTML or Markdown, and on the Dutch Wikipedia months with a capital, which one click corrects
- *Wikify*: the AI proposes links to other pages and wiki markup for plain text, for the page or for what you select; links to missing pages and disambiguation pages get a warning
- The AI never changes the text by itself: you see each edit apart and choose whether to apply it
- *Fact check and update*, with ready-made instructions for the whole article, the selected text, names, dates and numbers, living people, quotations, contradictions and outdated sentences: the AI looks up on the web whether the claims are true, says what it could not confirm, and proposes an edit with a source for what is clearly wrong. Also in AI chat, and for a change in *Fighting vandalism*
- *Ask AI* is a conversation per page: refer to earlier questions, answers and edits, also after you close the app
- If someone edits the page in between, in another place, both edits are put together for you to check. In the same place, your text stays and is compared with the newest version
- Undo one change or one line in the difference, and click a line number to go to that line. Old and new stand side by side, or below each other if you prefer that
- *Check source*: puts a sentence next to the text of its source, at the place that looks most like it, and names the numbers that are not in the source. A page that is gone is read from the archive. The AI can judge whether the source says it, with the passage; the app checks that passage. A sentence that looks copied from the source is shown next to it, without AI
- *Check the sources*: the same for a whole article, as points to improve
- *Other languages*: subjects and sources that articles in up to four other languages have and yours does not, without AI. One click makes a footnote of a source. The AI can also name facts, with the sentence and whether its source says it
- *Link from other articles*: finds articles that mention the title without a link, and makes a task that links the first mention in each
- If you wish, the summary starts with the section you changed
- Titles are suggested while you type
- Create a page that doesn't exist yet

## Five small things

- For a first edit: five small improvements about a subject you choose, one at a time, with an explanation and the difference. No AI
- *Find five with AI*: the AI works out all five in one question. You see them together, take away what is not right, and publish the rest with one click
- Five kinds: a short description on Wikidata, a link to a disambiguation page, an article that nothing links to, a dead link with a saved copy, and a mistake in the markup. You choose which kinds to look for
- What was found is kept if the app closes during the search or while the AI is busy. You can then search for more, or have only the AI part done again
- Can be tried without an account, in test mode. The app asks you to log in when you first want to publish, and your text stays
- Later: how many of your improvements are still there, and who undid one and why

## Articles

- *Assess and improve articles*: paragraphs without a footnote, outdated sentences, a short introduction, long paragraphs, maintenance templates, a missing image, infobox, category or Wikidata item, and articles that no other article links to; optionally the AI's view of neutrality, structure and readability. Read the article below its points, and mark one that needs no change as all right to go to the next one
- *New article*: AI chat, your own writing and translated sections in one text. Invented footnotes are removed, and numbers that are in no source are reported. Publish it in your sandbox, as an article, or as any other page by its full title
- Ideas for a new article: what is still missing on a wish list, such as your own or one of Wikipedia's, or articles in another language that your wiki does not have, with those in the most languages first, or the missing articles that most pages link to
- Translating, on Wikipedia and seven sister projects: links, categories, files and citation templates are converted without AI; you translate each section yourself or start from an AI draft, and tick it off after comparing it with the original
- *Outdated sentences*: finds phrases like "currently" in your categories or a dump, and proposes an updated version. Each wiki has its own categories and signal words, with a starting list for fourteen languages

## Wikidata

- Open a whole item, by name, by number or from the browser: labels, descriptions and other names in every language, statements with qualifiers, sources and rank, and the pages on wikis. Each change is an edit of its own that you can revert, and is refused if somebody else changed the same thing
- Check a list of articles for a missing item, or a missing label or description in the language of the wiki, and fill them in line by line
- See each value with its date and source, and insert it with the source as a footnote. "Imported from Wikipedia" doesn't count as a source
- Compare an infobox with the item and choose which side to change
- Add a statement with a date and a source from the article's footnotes. A source is required, except for images, "instance of", the official website and identifiers
- Give a newer number priority over an older one, which stays
- Make a new item, after choosing what kind of subject it is and seeing possible duplicates
- *Software versions*: new versions of programs from Tweakers Downloads (the "Meuktracker"), compared with Wikidata. The day of release comes from the source that the article links to, often GitHub. Save the newer ones one by one, with their sources and the old version kept. Unfinished versions, and items with several current versions, are left to you. Looks every day by itself if you want, and tells you on the start screen; it only saves by itself as a scheduled task with an approved bot, and then only what is certain
- Dates before our era, decades, centuries and millennia, with the Julian or Gregorian calendar. You see how the app reads what you type
- Choose coordinates on a map, for an item and for `{{coord}}` or an infobox in the editor
- Not possible: dates vaguer than a millennium, lexemes, and merging items

## AI

- GitHub Copilot (`copilot`, the default, also with the free plan), OpenRouter (also with free models), Ollama on your own computer, Claude Code (`claude -p`), Codex (`codex exec`), the Anthropic API or the OpenAI API with the models behind ChatGPT, with your own login or key. The Anthropic API can take over when Claude Code reaches its limit (off by default)
- *AI chat*: ask about pages, talk pages, users, changes, guidelines and Wikidata on any Wikimedia wiki. The AI looks things up itself, also on web pages, and you see what it looked at, which AI and model you use, and which model gave each answer. It can also propose find and replace on many pages, which you start now or schedule. If you allow it, it makes, opens and starts tasks itself when you ask; their edits wait for your review
- It can propose a message or a reply on a talk page, a page to edit, or a list for a task. You can change the text first, and nothing happens until you click
- Conversations and their proposals are kept until you delete them, so that you can go on later without asking again
- *AI, help me!*: a button at the top that explains how something works in the app, with the manual, the screen you are on and the error you see
- *No AI*: one setting that hides everything that uses AI, and refuses it in the core as well
- The edit summary of an edit with AI text has `#AI` in it
- Claude Code, Codex and GitHub Copilot only get web search and WikiManitas's own tools, which read public pages of wikis and the web and look for archive links: no files, commands, hooks or other MCP servers
- Ask for an archive link: the AI looks for a copy in the Wayback Machine, or has the page saved there. It can't make up an archive link: one that didn't come from the Internet Archive is left out
- An edit only counts if the old text occurs exactly once on the page
- A limit per run in tokens or dollars
- Another title: the AI proposes it, for a new article or any page, and you apply it or move the page with a click

## Safeguards

- Nothing is saved without a click, one page at a time, with an adjustable pause between bot edits. Only two buttons in a task save more pages after one click: *Save automatically*, up to a number you set, and *Approve all* for a group with the same change. Neither takes edits by the AI, and both stop after three errors in a row, or when others undo three or more edits of the task
- A page or item that changed in the meantime isn't overwritten
- A message on your bot's talk page stops all saving until you mark it as read
- Pages with `{{nobots}}` or `{{in use}}` are skipped
- Edit summaries name the app, "via WikiManitas", so that others can see what an edit was made with. You can turn that off
- Test mode publishes nothing
- A backup every day, of which the last seven are kept; put one back in *Settings*. A damaged database is replaced by the last good copy
- A backup in another place, for another computer too: with your preferences, but never passwords, keys or accounts. You can leave the preferences out when you put it back
- A failed save stays on the screen until it succeeds or you close the message
- *Trash*: tasks, drafts, translations, schedules and AI conversations that you delete stay for 30 days, to put back with one click
- *Log*: everything published from the app, by type or search, with the page, the change and a button to revert. Edits that somebody else undid are marked. New Wikidata items, messages and edits by InternetArchiveBot can't be reverted there. Everything that matches can be exported as a table
- *Edits per week*: what you published, by kind or wiki, as a chart and a table, and how much is still there or was undone. With one click also the edits you made outside the app, on every Wikimedia wiki
- *Remind me* of a page on a later day, with a note, from the editor, the watchlist or a link; it is on the start screen from that day on

## Tabs

- A dot shows which pages have changes you did not publish yet
- A button in the header tells you about a new message on your own talk page
- Talk pages as a conversation: topics with their replies, what is new since your last visit, search and archives. Reply or start a topic in ordinary text, with a preview; the app finds the place and signs
- Archive a user talk page by year: the app divides the topics by their last comment, follows the names of the archives that are there, and adds the new ones to the list of archives
- Every part opens in a tab, and your tabs return after a restart, on the one you were in
- The title of the window shows the tab you are working in
- The start screen lists what you can continue with: tasks and outdated sentences to review, and pages, articles and translations you did not publish yet
- It also shows what you published last, including your edits on Wikidata
- *Search* (Ctrl+P): a few letters take you to a tab, a part of the app, a task, unfinished work, a setting or a page of the wiki
- With many tabs, a list of all of them that you can search
- Right-click a tab to refresh, duplicate or close it, to close the others, or to move all tabs to the side or back to the top
- Customize the bar at the top: move, remove and add buttons
- Customize the start screen: move and hide its sections and buttons, and add buttons for your tasks
- Keep tabs as favourites, in the menu under your name
- The menu under your name also has your user page, talk page, contributions and watchlist
- Drag tabs into the order you want, or use Ctrl+Shift+Page Up and Page Down
- Choose your own keyboard shortcuts, or switch them off; the app warns when a key is already in use
- F5 or Ctrl+R refreshes a tab (in bot edits only Ctrl+R: there, F5 calculates proposals)
- Zoom in and out with Ctrl++, Ctrl+- and Ctrl+0, or with Ctrl and the mouse wheel
- Back and forward, as in a browser: with the buttons, Alt+← and Alt+→, or the side of the mouse
- Reopen the tabs you closed last
- Can open by itself when you log in to your computer
- Right-click a link in the text, or a page in a list, to open it in a new tab, a new window or your browser
- Several windows next to each other, each with its own tabs; a draft is never open in two of them
- Right-click a file name to open the image in your browser
- Right-click selected text to copy it, search the wiki for it, ask the AI about it, or make a task that replaces it on every page
- Only the visible tab is loaded, so many tabs use little memory

## New versions

- Looks on GitHub once a day for a newer version (can be switched off)
- Downloads it in the background and installs it when you close the app, or right away if you want. Only when it is signed with the key of the project. On Windows, macOS and with the AppImage for Linux; elsewhere the app links to the download
- After an update, the start screen says once in a few sentences what is new, with a button for the full list since the version you had. The list stays in *Settings*

## Extensions

- Small programs by others that add buttons and checks to the editor, installed from a file under *Settings*, *Extensions*. They propose; you see the difference and publish. They cannot publish, log in or open files
- Each runs in a separate process with limits on time and memory, and is switched off after three failures in a row
- Some extensions for Firefox work in previews, such as *Middle Click On Page Closes Tab*, *Double Click On Page Closes Tab*, *Delete Tab*, *Multi Links Plus*, *ScrollKey*, *Translate Now*, *Swift Bookmarks for Diigo*, *Tab Center Reborn*, *Who Wrote That?*, *Wikipedia Peek*, *Entity Explosion*, *Wikimedia Commons Search*, *Resurrect Pages* and *Reverse Image Search*. Extensions made for Wikipedia find the title, the tools and the scripts of MediaWiki that they expect. Extensions can have a button with a popup at the top of the app, a panel beside the page, pages in tabs and shortcuts. They can add items to the menu of a right-click in a preview, and use the websites that you allow when you install them, also with a login that you give in a separate window. They work in previews and in the menu of text fields such as the editor, and if you want on the other screens of the app. One sentence says whether an extension can send the text of a page somewhere. A catalog with pictures installs them from addons.mozilla.org
- Extensions from the catalog are updated by themselves once a day (can be switched off). A version that may do more waits until you agree
- Simple user scripts (`.user.js`) work in previews and on the watchlist, such as *Firepatrol*, which patrols and thanks with one key
- Scripts that you load in your own `common.js` or `global.js` on a wiki work in previews too, if you choose them. The app always keeps them up to date. They do not get your login, so they cannot edit
- [How to write one](writing-extensions.md), with an [example](../examples/units)

## On Android

The same app and the same parts as on a computer, with these differences:

- AI only through OpenRouter, or with your own API key from Anthropic or OpenAI: Claude Code, Codex, GitHub Copilot and Ollama do not exist for Android
- No extensions, no programs or modules on each page, and no searching a database dump
- No tasks that start by themselves, no notification when a task has finished, and one window
- InternetArchiveBot and Quarry open in your browser; for a new query, the SQL is on the clipboard
- A backup every day, but no saving one elsewhere or reading one from a file
- No exporting of a task, a list or a log: Android hides the folder in which an app may put files
- Keep the app in view during a long task: Android can stop an app in the background

## Per wiki

| Part | Any Wikimedia wiki | The wiki in *Settings* (at first en.wikipedia.org) |
|---|---|---|
| Tasks, vandalism, single pages, template help, InternetArchiveBot | yes | yes |
| Wikidata values in the editor | yes | yes |
| Writing to Wikidata, comparing an infobox | yes, with the most fields in 14 languages | yes |
| Assessing, outdated sentences | yes | yes |
| New articles, translating | every Wikipedia | yes |
| Finding and repairing dead links | yes, with the citation templates of 14 languages | yes |
| Standard corrections | those that suit the wiki | yes |
| Risk score for vandalism | Wikipedias only | yes |
