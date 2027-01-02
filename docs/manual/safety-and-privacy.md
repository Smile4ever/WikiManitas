# Safety and privacy

This chapter also covers backups.

- [How the app protects you](#how-the-app-protects-you)
- [The emergency stop](#the-emergency-stop)
- [What is stored where?](#what-is-stored-where)
- [What goes to whom?](#what-goes-to-whom)
- [What is public?](#what-is-public)
- [Backups](#backups)
- [Removing everything](#removing-everything)

## How the app protects you

**Against mistakes**

- Nothing is saved without a click, one page at a time. There are two exceptions: "Save automatically", which you start yourself, and a [scheduled task](scheduled-tasks.md) for which you chose "Publish by itself".
- Before you save automatically, you can do [a trial](tasks.md#a-trial-first) with some pages chosen at random.
- A task that saves automatically stops when [others undo three or more of its edits](tasks.md#when-others-undo-the-edits), until you have looked at them.
- There is a pause between two edits, five seconds by default. You set it under "Publish".
- If a page has changed in the meantime, nothing is saved and the proposal is calculated again. For a single page, the app combines both edits if they are in different places; you check the result and publish again.
- Tasks skip pages with `{{nobots}}` or `{{in use}}`, and also disambiguation pages. You can turn off the latter. For a single page, `{{in use}}` only gives you a warning.
- Without an archived version, a dead link is not changed.

**Against the AI**

- The AI cannot publish, unless you schedule a task with the AI and choose that it publishes by itself. That only works with an approved bot account. It cannot read your files or start programs. In a conversation it can read public pages of Wikimedia wikis and web pages through the app, without your login and never in your local network. Otherwise Claude Code, Codex and GitHub Copilot only get web search and a tool of the app for archive links.
- What the AI proposes in a conversation, such as a message, only happens when you click. You see the full text first. The one exception is a task: with a box below the conversation you can [let the AI make, open and start tasks](using-ai.md#ai-chat). Their edits still wait for your review.
- An edit by the AI only counts if the old text occurs exactly once.

**Against others**

- Passwords and keys are in the keychain of your system.
- Programs and modules from somebody else's file are left out or turned off, until you turn them on yourself.
- Previews of pages contain no scripts. Websites open in your browser, not in the app. The exceptions are Quarry and the visual editor of the wiki, which have their own window, and IABot, which has a tab. These websites cannot use anything of the app.
- The app only fetches addresses from an article or from the AI if they are on the public internet, not in your own network.

> A program or module that you turn on runs with your permissions. Only use something you trust.

## The emergency stop

If somebody writes on the talk page of your account for tasks, saving stops. At the top you see who wrote, with "Open talk page" and "Read, continue". This way anyone can stop your bot if something goes wrong. You can still revert in the meantime.

The emergency stop does not apply to your edits by hand. You can turn it off under "Publish", but many wikis require bots to have such a stop.

## What is stored where?

| What | Where |
|---|---|
| tasks, lists, drafts, log, reminders, settings, AI usage | the file `wikimanitas.db` in the app's folder |
| backups | the folder `backups` next to it |
| bot passwords, permission through the browser, API key, logins at a website that you gave through an extension | the keychain: Windows Credential Manager, Keychain on macOS, or the secret service of your Linux system |
| your own pieces of text, recent reasons, sound, notifications, width of the column | the storage of the window. They are not in the daily backup. Your pieces of text, sound and notifications do go along with "Save a backup elsewhere" |
| what you export | your downloads folder |
| pieces of the map that you looked at | the folder `map` in the cache folder of the app. OpenStreetMap asks apps to keep them for a while; what is older than a month is deleted |
| internal errors of the app, which can have a piece of a page in them | `crash.log` in the app's folder, until you delete them in "Settings" |
| the conversation with the AI in the editor and in AI chat | in the database, until you delete the conversation, and then 30 days in the trash, unless you empty that first |
| the conversation for a new article | in the database, until you delete the article, and then 30 days in the trash, unless you empty that first |

The app's folder is called `org.itsafeature.WikiManitas`:

- **Windows:** in `%APPDATA%`
- **macOS:** in `~/Library/Application Support`
- **Linux:** in `~/.local/share`

The database is not encrypted. Anyone who can get into your account on your computer can read it. It contains no passwords.

## What goes to whom?

The app has no server of its own and collects no statistics. It talks to these services:

| Service | When | What |
|---|---|---|
| Wikipedia and other Wikimedia wikis | always | what you request and publish. Every request contains the name and version of the app and, if you have an account, your username. Wikimedia asks for this |
| Wikidata, Wikimedia Commons, Citoid, Lift Wing | for Wikidata, images, footnotes, the risk score and the class of an article | your search, the address of the source, or the number of an edit |
| The visual editor of the wiki | when you click "Visual editor" | the title and your text, also what you did not publish yet. The wiki turns it into a page to edit and does not publish it |
| OpenStreetMap | when you click "Choose on a map" | which part of the map you look at, and the name and version of the app. Not your username or the item |
| Quarry, IABot | when you open them | what you do there yourself |
| PetScan, PagePile | when you choose that source, and at each run of a scheduled task with it | the number or the address of the query or list. For a list of items, the app asks Wikidata for their pages |
| Check Wikipedia, a web page as a source for a list | when you choose that source | the address you request |
| websites used as sources | for dead links (also in Five small things), reading sources, "Check source", checking quotations, and when the AI reads a web page in a conversation | the app visits the page, as a browser would |
| Tweakers | when you look for new software versions, or every day if you ask for that | nothing about you; the app reads its public list. To look up a day of release it opens articles in a hidden window, as in a browser, with the cookies you allow there |
| GitHub and the websites of makers | when "Software versions" looks up the days of release | the name of the program |
| Internet Archive | for dead links and archive links | the address of the source |
| GitHub | once a day, if turned on | nothing about you. The app reads the number of the newest version, and downloads it if that is turned on |
| addons.mozilla.org, greasyfork.org | when you open the settings (for "Catalog"), when you install one from there, and once a day if you have one from the catalog and did not switch off updating | nothing about you. The app asks for the extensions in its catalog, in your language |
| the wikis that you use, and Meta | when you click "Show my scripts" in "Extensions", and if you chose scripts there, when the app starts and once an hour | your user name, in the address of your own pages such as `common.js`; those are public |
| websites of an extension | when you installed one that uses the internet | what the extension sends, possibly with the text of the page, and your login at that website if you logged in there through the extension. You see the websites before you install it |
| Google, Bing or DuckDuckGo | when you make a list with it | what you search for. The search opens in a window of the app, with the terms of that search engine |
| Anthropic or OpenAI, whichever you chose | only if you use AI | see below |

As with all internet traffic, every service sees your IP address.

### What does the AI receive?

| Part | What is sent |
|---|---|
| every question about a wiki | your agreements with the AI for that wiki |
| AI instruction in a task, also a scheduled one | your instruction, the title and wikitext of the page, the problem from a problem list, and your latest rejections and changes with the reasons, if that is turned on |
| "AI, help me!" | your question, the conversation so far, the part of the app you are in, the name of the tab (often the title of a page), the error at the bottom of the window, the wiki, whether test mode is on and whether you have an account, your system and the version of the app, and what the AI looks up on the wiki and on web pages |
| AI chat | your question, the conversation so far, the name of your account, the wiki, and what the AI looks up there: pages, talk pages, usernames, contributions, logs and web pages. From Fighting vandalism also the page, the edit and the username |
| Ask AI in the editor, also with a proposal of a task | your question, the text, what was changed in it, the warnings that the app shows about it, the conversation so far, the latest edits to the page with the usernames, times, summaries and changed lines, and what the AI looks up on the wiki and on web pages |
| Write a rule in a task | your description, the wiki, whether the task leaves protected text and archive links alone, and its first rule with what went wrong, if that has to be repaired. Not the pages on which the app tries the rule |
| Query for Quarry | your description, the wiki, the query so far and the error from Quarry, and what the AI looks up on the wiki and on web pages |
| Vandalism | title, summary and the changed lines. Not the username, unless it is in the summary or the text |
| Watchlist | for sorting: the titles, usernames, summaries and changed lines. For choosing what can go: what you want to keep, and the titles you follow. Your watchlist is otherwise private |
| New article | your text, the content of your sources and the conversation |
| Translating | the section, without footnotes and templates |
| Assessing articles | title and wikitext |
| Check source, Check the sources | title, paragraph and sentence, and the text of the source |
| Facts with AI | the text of both articles, and after that what is sent for "Check source" |
| Outdated sentences | title, paragraph and sentence |

With Claude Code, Codex or GitHub Copilot this goes through the program on your computer, with the API directly. It ends up at Anthropic, at OpenAI if you chose Codex or its API, at GitHub and the maker of the model if you chose GitHub Copilot, or at OpenRouter and the maker of the model if you chose that; with a model on your own computer (Ollama) it stays there, and their terms apply. The app asks OpenAI not to keep the conversation (`store: false`). It tells GitHub Copilot not to keep the conversation in your GitHub account, and deletes what the program wrote down about it on your computer. Do not put private information in an instruction.

If you chose "No AI", nothing is sent.

## What is public?

- Everything you publish, with your username and the time. It stays in the history even after you revert it.
- A thank-you.
- A message on a talk page.
- Queries you run on Quarry.
- A new copy at the Internet Archive, even in test mode.

## Backups

Every day the app makes a copy of your tasks, drafts, log and settings. It keeps the last seven, or the last two if the database is larger than about 300 MB. You find them in "Settings", under "Storage".

### Putting back a backup

1. Choose a date at "Backup".
2. Click "Put this backup back" and confirm with "Yes, replace what I have now".

This replaces everything. The app first makes a copy of what you have now, so you can go back.

### A copy in another place

The daily copies are on the same disk. If it breaks, you lose everything. So click "Save a backup elsewhere" now and then and choose an external drive, for example.

That file has your tasks, drafts, log and [preferences](#preferences-in-a-file). Passwords, keys and the names of your accounts are not included in the preferences. Drafts, tasks and conversations with the AI are, so do not give the file to others.

### A copy from a file

1. Click "Use a backup from a file" and choose the file. You see which preferences are in it.
2. Take away the tick at "Take over the preferences too" if you only want your tasks, drafts and log. Do that too if the file is from somebody else.
3. Click "Put this backup back" and confirm with "Yes, replace what I have now".

Programs and modules in tasks, extensions and schedules are turned off. This is for your safety: the file may come from somebody else.

#### Preferences in a file

| Goes along | Stays as it is on this computer |
|---|---|
| language of the app, shortcuts (not your own keys for approving and reverting), colours, place of the tabs, the bar at the top, sound and notifications | your accounts, passwords and keys, and your default wiki |
| watchlist, the pause between edits and the emergency stop. The file can only make these last two more careful | test mode, and "Mark edits as bot edits" |
| categories and signal words for outdated sentences | which AI you use, the model and its limits |
| your agreements with the AI | programs, folders and addresses of services |
| the other wikis you added | "My bot is approved here": tick that again yourself |
| your own edit summaries, favourites and pieces of text | opening at login, and everything that the app does by itself every day |

This also works with a file that you saved with an older version, or with one of the daily copies.

### If the database is damaged

The app then puts back the last good copy itself when it starts. The damaged file is kept, with `damaged` in its name.

### If the database gets large

"Delete old texts" removes the full text of pages you finished more than 30 days ago. You can still revert them.

## Removing everything

1. Log out of every account in the app. This removes the passwords from the keychain.
2. In "Settings", under "AI", delete your key with "Delete saved value". Do that for each route you used.
3. Close the app, uninstall it, and delete the folder `org.itsafeature.WikiManitas`. If you used the map, there is another folder with that name in the cache folder of your system (on Windows `%LOCALAPPDATA%`).
4. On Wikipedia, withdraw your bot password at Special:BotPasswords, or your permission at Special:OAuthManageMyGrants.
