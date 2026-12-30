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
- There is a pause between two edits, five seconds by default. You set it under "Publish".
- If a page has changed in the meantime, nothing is saved and the proposal is calculated again. For a single page, the app combines both edits if they are in different places; you check the result and publish again.
- Bot edits skip pages with `{{nobots}}` or `{{in use}}`, and also disambiguation pages. You can turn off the latter. For a single page, `{{in use}}` only gives you a warning.
- Without an archived version, a dead link is not changed.

**Against the AI**

- The AI cannot publish, unless you schedule a task with the AI and choose that it publishes by itself. That only works with an approved bot account. It cannot read your files or start programs. In a conversation it can read public pages of Wikimedia wikis and web pages through the app, without your login and never in your local network. Otherwise Claude Code, Codex and GitHub Copilot only get web search and a tool of the app for archive links.
- What the AI proposes in a conversation, such as a message, only happens when you click. You see the full text first.
- An edit by the AI only counts if the old text occurs exactly once.

**Against others**

- Passwords and keys are in the keychain of your system.
- Programs and modules from somebody else's file are left out or turned off, until you turn them on yourself.
- Previews of pages contain no scripts. Websites open in your browser, not in the app. The exceptions are Quarry and the visual editor of the wiki, which have their own window, and IABot, which has a tab. These websites cannot use anything of the app.
- The app only fetches addresses from an article or from the AI if they are on the public internet, not in your own network.

> A program or module that you turn on runs with your permissions. Only use something you trust.

## The emergency stop

If somebody writes on the talk page of your account for bot edits, saving stops. At the top you see who wrote, with "Open talk page" and "Read, continue". This way anyone can stop your bot if something goes wrong. You can still revert in the meantime.

The emergency stop does not apply to your edits by hand. You can turn it off under "Publish", but many wikis require bots to have such a stop.

## What is stored where?

| What | Where |
|---|---|
| tasks, lists, drafts, log, settings, AI usage | the file `wikimanitas.db` in the app's folder |
| backups | the folder `backups` next to it |
| bot passwords, permission through the browser, API key, logins at a website that you gave through an extension | the keychain: Windows Credential Manager, Keychain on macOS, or the secret service of your Linux system |
| your own pieces of text, recent reasons, sound, notifications, width of the column | the storage of the window. They are not in a backup |
| what you export | your downloads folder |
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
| Quarry, IABot | when you open them | what you do there yourself |
| Check Wikipedia, a web page as a source for a list | when you choose that source | the address you request |
| websites used as sources | for dead links (also in Five small things), reading sources, "Check source", checking quotations, and when the AI reads a web page in a conversation | the app visits the page, as a browser would |
| Tweakers | when you look for new software versions, or every day if you ask for that | nothing about you; the app reads its public list. To look up a day of release it opens articles in a hidden window, as in a browser, with the cookies you allow there |
| GitHub and the websites of makers | when "Software versions" looks up the days of release | the name of the program |
| Internet Archive | for dead links and archive links | the address of the source |
| GitHub | once a day, if turned on | nothing about you. The app reads the number of the newest version, and downloads it if that is turned on |
| addons.mozilla.org, greasyfork.org | when you open the settings (for "Catalog"), when you install one from there, and once a day if you have one from the catalog and did not switch off updating | nothing about you. The app asks for the extensions in its catalog, in your language |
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
| Ask AI in the editor | your question, the text, the conversation so far, the latest edits to the page with the usernames, times, summaries and changed lines, and what the AI looks up on the wiki and on web pages |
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

The daily copies are on the same disk. If it breaks, you lose everything. So click "Save a backup elsewhere" now and then and choose an external drive, for example. Passwords and keys are not included.

### A copy from a file

"Use a backup from a file" takes over tasks, drafts and the log, but **not** the settings. Programs and modules in tasks are turned off. This is for your safety: the file may come from somebody else.

### If the database is damaged

The app then puts back the last good copy itself when it starts. The damaged file is kept, with `damaged` in its name.

### If the database gets large

"Delete old texts" removes the full text of pages you finished more than 30 days ago. You can still revert them.

## Removing everything

1. Log out of every account in the app. This removes the passwords from the keychain.
2. In "Settings", under "AI", delete your key with "Delete saved value". Do that for each route you used.
3. Close the app, uninstall it, and delete the folder `org.itsafeature.WikiManitas`.
4. On Wikipedia, withdraw your bot password at Special:BotPasswords, or your permission at Special:OAuthManageMyGrants.
