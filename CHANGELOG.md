# Changelog

What changed in each version of WikiManitas. The newest version is at the top.
Everything WikiManitas can do now is listed in [docs/features.md](docs/features.md).

## 0.24.0 (not released yet)

### Added

- The AI can make, open and start tasks when you ask for it, in AI chat and in "Ask AI" in the editor. Tick the box for it below the conversation first; it is off by default. The edits still wait for your review, and a task that publishes by itself or runs a program only starts when you click. [More about it](docs/manual/using-ai.md#ai-chat).

### Changed

- On Android, the browser goes back to the app by itself after you log in or connect to OpenRouter. If your browser does not allow that, tap "Back to WikiManitas" on the page. [More about it](docs/manual/android.md#logging-in).
- "Find dead links" now also proposes an archived version for a link to a site that does not respond. Before, it only said "Not responding, not changed". You check these yourself: they are never published by themselves. [More about it](docs/manual/choosing-edits.md#dead-links).

### Fixed

- Text that the AI writes no longer has links with a needless label, such as `[[Geometry shader|''geometry shader'']]`. It is now `''[[geometry shader]]''`, in edits, new articles, translations and outdated sentences. Links that were on the page already stay as they are. The standard correction "Simplify links" does this too.
- A proposal of the AI to find and replace text with a new line in it, such as a template on a line of its own, is no longer left out as incomplete. In the proposal, a new line is `\n`. If a proposal is left out for another reason, the AI now knows that when you ask again. [More about it](docs/manual/using-ai.md#ai-chat).
- In "Assess articles", an article that opens slowly no longer comes in front when you went to another tab in the meantime.

## 0.23.0 (2027-01-01)

### Added

- "Archive by year" on the talk page of a user: old topics go to one archive for each year, by their last comment. You first see which topics go where, can keep some of them, and can change the name of the archives. Topics from this year stay. The list of archives gets a link to each new one. [More about it](docs/manual/talk-pages.md#archiving-by-year).
- Ready-made fact checks in "Ask AI", in a row "Fact check and update": the selected text, names, dates and numbers, living people, quotations, and contradictions in the article, next to the whole article. The button for outdated sentences is there too, and now also says which date each newer fact is from. AI chat has them for an article or a claim, and "Fighting vandalism" for a change. The app now says there that the result depends on the AI model, and that the most capable ones are the most reliable. [More about it](docs/manual/editing-a-page.md#fact-check-and-update).
- "A website is gone", a new ready-made task: enter a website that disappeared or has another owner now, and the app puts archived versions in the place of its links, also if something still responds there. With the last good year, it never takes a later version. It can also start by itself at set times. [More about it](docs/manual/recipes.md#19-a-website-that-is-gone).
- Customize the start screen: move or hide its sections and the buttons under "Start something new", and add buttons for your own tasks and for ready-made ones. Click "Customize start screen" at the bottom. [More about it](docs/manual/start-screen-and-tabs.md#customize-the-start-screen).
- "Repair broken archive links", another one: for links to the Wayback Machine with a second archive link in them, a space in the address, or no address. It is also a standard correction for every task. [More about it](docs/manual/recipes.md#20-repairing-broken-archive-links).
- Scripts that you load in your `common.js` or `global.js` on Wikipedia can work in previews too: in "Settings", under "Extensions", click "Show my scripts" and tick what you want. The app always keeps them up to date. They do not get your login, so a script that edits, such as Twinkle, does not work here. [More about it](docs/manual/settings.md#scripts-from-your-wiki-account).
- One of those scripts can put a template on top of a page, such as `SpeedyNuweg.js` on the Dutch Wikipedia: its button opens the page in the editor with the template and the edit summary filled in, and you publish it.
- The check for dead links recognizes domains that are for sale at Nameshift.
- "Get my other edits" in "Edits per week": also counts the edits you made outside the app, with all your accounts that are in the app, on every Wikimedia wiki. After the first time, the app keeps them up to date when you open the screen. [More about it](docs/manual/log.md#your-other-edits).
- Every chat with the AI now shows which AI and which model you use, with "Change" behind it. Below each new answer you see which model gave it, also when another one took over or Copilot chose it. [More about it](docs/manual/using-ai.md#which-ai-answers).

### Changed

- Edit summaries on Wikipedia now end with "via WikiManitas", so that others can see what an edit was made with. On Wikidata that was already so. Switch it off, for both, in "Settings", under "Publish", with "Name WikiManitas in the edit summary". [More about it](docs/manual/settings.md#publish).
- The choice of AI is now in groups: free to start, with a paid subscription, and pay for what you use. New users start with GitHub Copilot, which also works with its free plan, and on Android with a free model of OpenRouter; your own choice stays as it was. The path to Copilot, Claude Code or Codex is now under "Advanced", because the app almost always finds it by itself. [More about it](docs/manual/using-ai.md#choosing-a-route).
- "Bot edits" and "Scheduled tasks" are now one part of the app: "Tasks". It lists your tasks of every wiki, and shows which ones start by themselves and when: those are at the top, under "Scheduled tasks", with "One-time tasks" below. "New task" first asks what you want to do. In each task there is a new step "3. Run", where you start it yourself or choose the times at which it starts by itself; "Save automatically" and "Trial first" are there too. Reviewing is now step 4. Your tasks, schedules and results stay as they were. [More about it](docs/manual/tasks.md).
- After an update, the message on the start screen now sums up what is new in a few sentences, in your own language. "Details" opens the full list, and × closes the message. [More about it](docs/manual/getting-started.md#new-versions).
- What an extension may do is easier to read: one sentence says whether it can send the text of a page somewhere, and the rest is under "What else it may do". Instead of four places there is one tick, "Also on other screens of the app". What an extension adds to the menu of a right-click is now also in text fields. [More about it](docs/manual/settings.md#where-an-extension-works).
- A task for improving articles with AI also lets you choose other parts later in step 2.
- A task that is finished now has a button "Start again", which checks the skipped pages and the errors once more, and the screen says what "Skipped" means. Before, you first had to tick "Skipped" to find a button for that. [More about it](docs/manual/tasks.md#what-do-you-want-to-see).
- "Account for bot edits" is now called "Account for tasks". Which account does what stays the same.
- "Ask AI" is open right away beside the text when you open a page in the editor, if the window is wide enough and you use the AI. If you close it, the app remembers that for the next pages. [More about it](docs/manual/editing-a-page.md#asking-the-ai).
- The menu of a right-click no longer shows items of extensions that you cannot use at that moment, such as "Move to start" in Tab Center Reborn for a tab that is there already. Before, they were grey.
- "Edit article" in "Outdated sentences" opens the whole article in the editor, with the proposal next to it as a point to improve. "Apply" puts it in the text, and you can improve the rest in the same edit. The button "Edit", which only changed the sentence, is now called "Edit sentence". [More about it](docs/manual/outdated-sentences.md#step-by-step).
- On a talk page, what is above the first topic, such as a template with links to the archives, is now simply at the top, without a title to open. The three topics with the latest activity are open right away. [More about it](docs/manual/talk-pages.md#reading).
- The editor for a proposal of a task is now the same as the one for a single page: with "Ask AI" beside the text, "Wikify", "Check source", "Other languages", "Clean up markup", "Repair dead links", "Edit one section" and "Preview beside the text". The AI also sees what the task changed, and the warnings. [More about it](docs/manual/tasks.md#reviewing-a-proposal).

### Fixed

- Links to archived versions no longer have `:80` in the address of the page, as in `http://www.example.org:80/`. The Wayback Machine gives it that way, and the link works without it.
- What you take off "Continue" on the start screen with × now also disappears from the list that "Search" shows before you type. It comes back in both places when something changes, and you still find it by its name. [More about it](docs/manual/start-screen-and-tabs.md#search).
- The suggested edit summary now only mentions what differs from the page on the wiki. What you added and then undid or replaced before publishing is no longer in it, also when you did that by hand or closed the app in between. [More about it](docs/manual/editing-a-page.md).
- Starting the app with `--task "Name of the task" --start` now also starts the task when it was the last one you had open. Before, it only came in front. [More about it](docs/manual/tasks.md#starting-a-task-from-a-shortcut).
- A reason for rejecting that you typed right when the proposals were ready no longer disappears.
- If your only account is a bot account, "Accounts" in "Settings" now asks whether you also have a normal account, instead of a bot account. [More about it](docs/manual/start-screen-and-tabs.md#more-than-one-account).
- Changing a scheduled task no longer removes its groups of rules: rules with an empty "Find" and subrules.
- The buttons for a list, `*` and `#`, now also work on an empty line and with the cursor at the start of a line. Before, they removed the line break in front of it.
- "Find five with AI": if you go to another screen while your improvements are being published, you now see what was published when you come back.
- Extensions such as Translate Now no longer offer to translate the whole page on a screen of the app itself, such as Settings: it has no web address, so that gave nothing. Translating selected text still works there.
- An installed user script, such as Firepatrol, now shows its icon in "Extensions" too, and not only in the catalog.
- The trash no longer says that something is back in its place when putting it back failed.
- Do you sign a message on a talk page yourself, with `~~~~` on a line of its own? Then your signature now also comes on a line of its own.
- In Settings, the button "Report a problem" no longer sticks to the text above it.
- On Windows, the app now also finds GitHub Copilot if you only have its desktop app. You do not have to install Copilot CLI then.
- If you quickly choose another wiki or task, a late answer about the one before no longer ends up on the screen.

## 0.22.0 (2027-01-01)

### Added

- Log in with the browser, on Wikipedia and all its sister projects: Wikimedia has approved WikiManitas. You log in on Wikipedia itself and give permission; the app never sees your password. This is now the first choice, and a bot password still works. [More about it](docs/manual/getting-started.md#logging-in-with-the-browser).
- For developers: `npm run restart` replaces the open app by the version you just built, but only when nothing is running in it. [More about it](docs/development.md#restarting-the-app-after-a-build).
- "Which kinds?" in "Five small things": choose what the app looks for, such as only descriptions and links to disambiguation pages. What is off is not looked for, so without "Dead links" the app visits no websites. Your choice is remembered. [More about it](docs/manual/five-small-things.md#choosing-the-kinds).
- "Have the AI work these out" in "Five small things": if the app closes, the AI fails or you stop it, you can have only the AI part done again, without a new search. [More about it](docs/manual/five-small-things.md#going-on-later).
- "Ready-made tasks" above your tasks in "Bot edits": correct a spelling mistake, rename a category or a template parameter, replace an image, find articles without a certain template, repair dead links, or resolve links to a disambiguation page. You fill in two or three fields, and the app finds the pages and makes an ordinary task that you can still change. You also find them with "Search" (Ctrl+P). [More about it](docs/manual/recipes.md#ready-made-tasks).
- "Replace a web address", one of those ready-made tasks: enter the old and the new address, and the app finds the articles, says how many there are and makes the task with the rule. It also finds the address with http or https, with or without www. and with or without a slash at the end, and leaves longer addresses and archive links alone. No AI needed, and nothing is published until you approve it. [More about it](docs/manual/recipes.md#18-replacing-a-web-address-everywhere).
- One rule of find and replace can now change templates, footnotes, links and quotes while the others leave them alone, or the other way round. You choose this under "More" of the rule. [More about it](docs/manual/find-and-replace.md#protected-text).
- When find and replace does nothing on a page, you see why: hits in protected text, in archive links, or with other upper or lower case. Both under "Try out rules" and with the pages that were skipped. [More about it](docs/manual/find-and-replace.md#why-did-a-rule-do-nothing).
- "Replace everywhere…" in the menu for selected text: makes a task that replaces that text on every page. You only fill in what it should be; until then the rule is off. [More about it](docs/manual/find-and-replace.md#replacing-selected-text-everywhere).
- "Search Wikipedia" and "Ask the AI about this" in the menu for selected text. The question goes to the input field of the AI chat, and is not sent until you do that. [More about it](docs/manual/start-screen-and-tabs.md#selected-text).
- "Group identical changes" in step 3 of a task: the same replacement on 700 pages is judged once. You see each change with an example and the number of pages, and approve or reject the whole group. Pages with a warning, a draft or an edit by the AI stay for you to review one by one. [More about it](docs/manual/tasks.md#approving-identical-changes-together).
- "Changed by" in step 3 of a task: shows only the pages that a certain rule, correction or other part changed. It works together with "Show" and the search field. [More about it](docs/manual/tasks.md#what-do-you-want-to-see).
- "Trial first" next to "Save automatically" in a task: the app chooses 10 pages at random, or another number, and you review them as usual. Then you see how many were right at once, changed or rejected, and with one more click the rest is saved automatically. [More about it](docs/manual/tasks.md#a-trial-first).
- A task that saves automatically, also a scheduled one, stops when others undid three or more of its edits. You see which edits, who undid them and why, and the task only goes on after you have looked. [More about it](docs/manual/tasks.md#when-others-undo-the-edits).
- "What is new?" on the start screen, the first time that a newer version runs: opens a list in the app of what changed since the version you used before. You find it again in "Settings", under "About WikiManitas", and with "Search". [More about it](docs/manual/getting-started.md#new-versions).
- Your preferences in "Save a backup elsewhere", such as the bar at the top, your other wikis, your own edit summaries and favourites. Passwords, keys and accounts are never among them. When you use a backup from a file you see which preferences are in it, and you can leave them out. This works with older files too. [More about it](docs/manual/safety-and-privacy.md#preferences-in-a-file).
- "Export" on the *Log* screen: saves everything that matches your search and type as a table for a spreadsheet, not only the 500 edits on the screen. From this version on, the table also says which account published each edit. [More about it](docs/manual/log.md#exporting).
- "Query on Quarry" as the source of a scheduled task: paste the address or the number, see how old the result is and choose the column with the page. Each run takes the latest result, and `%%quarry:column%%` works in your edits. [More about it](docs/manual/scheduled-tasks.md#quarry-petscan-and-pagepile).
- "Find and replace" and "Replace a web address" right in the form of a scheduled task, without making a task in Bot edits first. [More about it](docs/manual/scheduled-tasks.md#find-and-replace-in-the-form).
- "Start now" next to "Save" in the form of a scheduled task: runs it right away, without choosing a time. [More about it](docs/manual/scheduled-tasks.md#scheduling-a-task).
- "Query on PetScan" and "List on PagePile" as sources for a list, in Bot edits and in scheduled tasks. Items on Wikidata become the pages of your wiki. [More about it](docs/manual/making-lists.md#petscan-and-pagepile).
- "Rule sets" below the rules of find and replace: keep the rules of a task under a name and add a copy to another task. You can rename, remove, export and import a set. [More about it](docs/manual/find-and-replace.md#rule-sets).
- Examples with a rule, under "More": what a text should become, or that it must stay as it is. The app checks them while you change any rule of the task, and says which ones fail and why. [More about it](docs/manual/find-and-replace.md#examples-with-a-rule).
- "Have the AI write a rule": describe what should change, and the AI proposes a rule. The app runs its examples and shows what the rule would change on up to 20 pages from your list. It is only added when you click "Use this rule". [More about it](docs/manual/find-and-replace.md#having-the-ai-write-a-rule).
- "Shortcuts" in "Settings": choose your own keys, for the single letters as well as for combinations such as Ctrl+K, or switch a shortcut off. The app refuses a key that is in use already or that your system needs. F1 shows the keys as you set them. [More about it](docs/manual/shortcuts.md#your-own-shortcuts).
- "Table" above the text: the table at the cursor opens as a grid, in which you edit cells, insert, move and delete rows and columns, and set headers, a caption and sorting. You can paste cells from a spreadsheet, and make a new table. What you do not change stays exactly as it was, and a table that cannot be edited safely is refused. [More about it](docs/manual/editing-a-page.md#tables).
- "Edit one section": the text field shows only the section you choose. The draft, the difference, the checks and publishing keep working with the whole page, and the edit summary starts with the name of the section. [More about it](docs/manual/editing-a-page.md#editing-one-section).
- "Merge identical footnotes" under "Footnote" in the editor: footnotes with exactly the same content become one with a name, and short references to it. You see the difference first. Footnotes with another page number or day of access stay apart. [More about it](docs/manual/editing-a-page.md#the-same-footnote-more-than-once).
- "Check source" and "Check the sources" say when a sentence looks like the text of its source, and "Check source" shows both next to each other. It needs no AI for that. It is a reason to look, not proof. [More about it](docs/manual/editing-a-page.md#text-that-looks-copied).
- "Side by side" above every difference: turn it off to have the new line below the old one, also in a wide window. Your choice is remembered. [More about it](docs/manual/editing-a-page.md#draft-difference-and-preview).
- Wikidata: choose coordinates on a map. Also in the editor, for `{{coord}}` and infoboxes with coordinates. The map comes from OpenStreetMap and only loads when you ask for it. [More about it](docs/manual/wikidata.md#choosing-coordinates-on-a-map)
- Wikidata: dates before our era, decades, centuries and millennia, such as `44 BC`, `1950s` and `7th century`. You see how the app reads what you type. [More about it](docs/manual/wikidata.md#opening-a-whole-item)
- "Filters" in "Fighting vandalism": show only changes by new accounts, with certain change tags, with large removals or additions, or in one category. You see which filters are on and how many changes they hid, and "Follow live" uses them too. The app remembers them for each wiki. [More about it](docs/manual/fighting-vandalism.md#filters).
- "Look through all edits" in "Fighting vandalism": the recent edits by one user, across pages, in one list. You see the difference, which edits are still the latest version and which were reverted already, and decide about each one. Also with "Edits by a user", where you type a name. [More about it](docs/manual/fighting-vandalism.md#all-edits-by-one-user).
- "All my wikis" on the watchlist: the changes on all your wikis in one list, with the wiki next to each page. Marking as seen, thanking and editing work on the wiki of the page. A wiki that does not answer is named, and the others are still shown. [More about it](docs/manual/watchlist.md#all-your-wikis-in-one-list).
- "Remind me" in the editor, on the watchlist and in the menu of a link: brings a page back in a week, two weeks, a month or on a day you choose, with a note. You see it on the start screen from that day on, and get a notification if the app is open. [More about it](docs/manual/start-screen-and-tabs.md#reminders).
- "Edits per week" on the start screen and in the log: how many edits you published, by kind or by wiki, as a chart and a table, and how many are still there or were undone. It is counted on your computer, without edits in test mode. [More about it](docs/manual/log.md#edits-per-week).
- Talk pages as a conversation: every topic with its replies, who wrote them and when. What is new since your last visit is marked, and you can search, sort and open the archives. You reply or start a topic in ordinary text, see first what will be posted and where, and the app signs it. What you did not post yet is kept. [More about it](docs/manual/talk-pages.md).
- "Look around first" when you start for the first time: try everything in test mode and log in later. When you first want to publish, the app asks you to log in right there, and what you typed stays. [More about it](docs/manual/getting-started.md#logging-in-later).
- Making a bot password is explained step by step in the app, with the permissions to tick as Wikipedia names them. Paste the text that Wikipedia then shows, and the username and password are both filled in. If you enter your normal password, the app notices and sends nothing. [More about it](docs/manual/getting-started.md#logging-in-with-a-bot-password).
- "Not allowed yet" at an account: what your bot password may not do yet, before you run into it, and how to change that. [More about it](docs/manual/start-screen-and-tabs.md#what-a-login-may-not-do-yet).
- For developers: the screen tests also run on Windows in CI.

### Changed

- Closing the app now also asks first when a task, a search such as "Five small things", a question to the AI, the visual editor or a save is still busy, and says what would stop. Before, it only asked during a scheduled task. With more windows open, a window asks only when you would lose something. [More about it](docs/manual/start-screen-and-tabs.md#closing-the-app).
- "Five small things" keeps what it finds while it is still searching. If the app closes halfway, you see what was found until then, and "Search for more" fills it up to five. [More about it](docs/manual/five-small-things.md#going-on-later).
- A task in which every rule is switched off no longer offers "Start task", because it would change nothing.
- "Save a backup elsewhere" no longer has all your settings in the file, only the preferences that can go along to another computer. [More about it](docs/manual/safety-and-privacy.md#preferences-in-a-file).
- The computer and the screen now also stay on while a task runs on macOS and Linux, not only on Windows. You can turn that off in "Settings", under "General": "Keep the computer and the screen on while a task runs". On Linux it depends on your desktop. [More about it](docs/manual/settings.md#general).
- A scheduled task that keeps its edits for you no longer needs a bot account. Publishing by itself still does. [More about it](docs/manual/scheduled-tasks.md#what-you-need).
- A scheduled task no longer counts a run as failed for its automatic pause when Quarry, PetScan or PagePile cannot be reached.
- The app's shortcuts with a letter now also work on a keyboard without Latin letters, such as a Russian or Arabic one: there the place of the key counts.
- The correction "Merge identical footnotes" gives names that say something, such as "bbc" or "Smith2001", and also merges footnotes in the same group, in a list of footnotes, or with two different names. The whole footnote no longer ends up in an infobox, where it might not be shown. [More about it](docs/manual/editing-a-page.md#the-same-footnote-more-than-once).
- A difference in a narrow panel now also shows the new line below the old one, not only in a narrow window.
- Wikidata: for a date before 1583 the app now takes the Julian calendar unless you choose otherwise, as Wikidata does
- Comparing an infobox with Wikidata understands dates before our era, decades and centuries
- "Talk page" in the menu under your name, "Open talk page" at a new message or the emergency stop, "Talk" in the editor, the subjects on a user's talk page in "Fighting vandalism", and "Ask on their talk page" in "Five small things" now open the talk page as a conversation in the app. "Open in the editor" is one click away.

### Fixed

- "Name the section" no longer takes a heading in a comment, a template or `<nowiki>` for a section.
- Wikidata: "jaren 1980" in a Dutch infobox is no longer read as the year 1980
- A short failure of the connection no longer stops what the app is reading from Wikipedia: it tries again a few times, for a few seconds. An edit is never sent twice, and "Stop" works right away.

## 0.21.0 (2026-12-31)

### Added

- A notification of your system when a task has finished while you are in another program, with the result. You can turn that off in "Settings", under "General". [More about it](docs/manual/settings.md#general).
- On Windows the screen now stays on too while a task runs, so that a laptop does not go to sleep halfway. You can turn that off in "Settings", under "General": "Keep the computer and the screen on while a task runs". [More about it](docs/manual/settings.md#general).
- Find and replace from the AI chat: ask to replace a web address or another text everywhere, now or at a set time, such as every night. You check the proposal and click "Start task" or "Schedule". Scheduled tasks can also get their pages from "External link". [More about it](docs/manual/using-ai.md#ai-chat).
- "Pause" next to "Stop" while a task runs: it waits before the next page, until you click "Go on". [More about it](docs/manual/scheduled-tasks.md#following-the-work).
- "Publish as" with your own name, next to "Approve and publish" in a task: saves that one page with your account for edits by hand instead of your bot. [More about it](docs/manual/tasks.md#reviewing-a-proposal).
- "Wikify" among the points to improve: when you open an article, the app looks by itself for hardly any links, for HTML or Markdown, and on the Dutch Wikipedia for months with a capital, such as "17 April 2010". It needs no AI for that and changes nothing until you click. [More about it](docs/manual/editing-a-page.md#wikify).
- "AI, help me!" at the top: ask how something works in WikiManitas. The AI has the manual, and knows which screen you are on and which error you see. The answer stays next to your work, so you can do what it says. [More about it](docs/manual/using-ai.md#ai-help-me).
- "Scheduled tasks" on the start screen: the AI or a script does work by itself at the time you choose, such as every night, always with your bot account. You see the progress, what happened on each page and how earlier runs went. The edits wait for your review, or are published by themselves if you choose that. Ready to choose: improving articles with AI, where you tick what should be improved, finding dead links, and updating software versions on Wikidata. [More about it](docs/manual/scheduled-tasks.md).
- Extensions from the catalog update themselves, once a day. If a new version may do more than the one you have, the app asks you first. You can switch it off in "Settings", under "Extensions". [More about it](docs/manual/settings.md#updating-extensions).
- "Recently published" on the start screen: the last pages you published, and your last edits on Wikidata. Click one to work on it again. [More about it](docs/manual/start-screen-and-tabs.md#the-start-screen).
- "Visual editor" above the text: edit your text in the visual editor of the wiki itself, also a draft you did not publish yet. What you do there comes back in the app, where you check and publish it. [More about it](docs/manual/editing-a-page.md#the-visual-editor).
- More than one window. Ctrl+N opens one, and with a right-click you move a tab to a window of its own. Each window has its own tabs. [More about it](docs/manual/start-screen-and-tabs.md#more-windows).
- "Fact check this article." among the questions in "Ask AI": the AI looks up on the web whether the claims in your article are true, and proposes an edit with a source where one is clearly wrong. [More about it](docs/manual/editing-a-page.md#asking-the-ai).
- "Open link in new window" in the menu of a link, next to "Open link in new tab" and "Open link in web browser". The first two open the page in WikiManitas.
- Zoom: Ctrl++ makes everything larger, Ctrl+- smaller, and Ctrl+0 brings back the normal size. Ctrl with the mouse wheel works too. [All shortcuts](docs/manual/shortcuts.md).
- "Leave archive links alone" below the rules to find and replace, on by default: when you replace a web address on many pages, the links to an archived version of it keep working. [More about it](docs/manual/find-and-replace.md#protected-text).
- "Start task" in step 1 and 2 of a task: saves your changes and goes on to the proposals right away. Before, you had to find your own way to step 3. [More about it](docs/manual/tasks.md#calculating-proposals).

### Changed

- "Find dead links" also looks for an archived version when the certificate of a site is not valid. It used to say only "Not responding". You check these yourself: they are never published by themselves. [More about it](docs/manual/choosing-edits.md#dead-links).
- While a task runs, you see how far it is as a percentage, also at the start of the title of the window, on the button in the taskbar and, for a scheduled task, on the tab "Scheduled tasks". [More about it](docs/manual/scheduled-tasks.md#following-the-work).
- "Try out rules" starts with the text of the first page from your list, so you no longer choose a page first. [More about it](docs/manual/choosing-edits.md#trying-out-rules).
- In step 3 of a task you tick which pages you see, such as "To review" and "Published" together, instead of choosing one from a list. [More about it](docs/manual/tasks.md#what-do-you-want-to-see).
- "Revert everything" is now below the list of pages and in red, and you first type how many pages it is about. So you no longer click it by accident.
- When a link that is marked as dead responds again, there are two buttons with that message: "It works: remove the mark" and "It does not work: find an archived version". Both make a proposal that you review. The message is no longer shown twice.
- Right-click a selected address in a difference to open it in your web browser. That only worked without a selection.
- Tasks with the AI or "Find dead links" are faster: they work on several pages at the same time, three with the AI and four with dead links. A model on your own computer and a script still get one page at a time.
- A task that is busy now shows that when you open it: a bar at the top with the progress, the page and "Stop", and "Busy" in the list of tasks. Proposals appear while the others are still being made.
- "Find dead links" now says what it checked on a page without dead links: how many links, that there were none to check, or which site refused. It used to say only "No change needed".
- "Software versions" looks up the days of release by itself. You no longer have to click for it, and the window of Tweakers only appears when it asks for your privacy choice. [More about it](docs/manual/wikidata.md#new-software-versions).
- What you delete goes to the "Trash" and stays there for 30 days: tasks, drafts of new articles, translations, schedules and conversations with the AI. So the app no longer asks whether you are sure, and one click puts it back. You find it on the start screen, below the lists and in "Settings" under "Storage". [More about it](docs/manual/start-screen-and-tabs.md#the-trash).
- You no longer have to add another wiki first: "Wiki for this tab" on the start screen has all Wikipedias, by the name that their language gives itself, and Wikimedia Commons and other projects. The wikis you used before are at the top. [More about it](docs/manual/start-screen-and-tabs.md#other-wikis).
- "Go to" at the top is now called "Search", and only finds what is already there. "New article", "AI chat" and "Edit a single page" are no longer in it: you begin those on the start screen or with + for a new tab. [More about it](docs/manual/start-screen-and-tabs.md#search).
- Right-click the bar at the top to put the tabs at the side or back at the top. Right-click the button of an extension to switch that extension off. Everything in that menu has an icon.
- The page in your browser after logging in now looks like WikiManitas, with its logo, and shows at a glance whether it worked.
- The start screen now begins with "Edit a single page", where you fill in a title right away. It was there twice. The wiki and the language of the app, which you seldom change, are small at the top right. "Log" is no longer among the parts, because "View or revert what you published" above them already opens it. So the numbers of the parts after "Link maintenance" moved up.
- "Settings" no longer explains how to register an OAuth app of your own: that is work for whoever develops WikiManitas. The field for a client ID is only there for a wiki outside Wikimedia.
- "Assess and improve articles" now goes in three steps: choose articles, check, and improve. Each step only shows what you need there. In the editor you see which article of the list you are at, and "Back to the list" brings you back. [More about it](docs/manual/assessing-articles.md).
- "User page" and "Talk page" in the menu under your name open in your browser, to read, and no longer in the editor.
- What an extension adds to a menu now has the icon of that extension in front of it.
- "About WikiManitas" in "Settings" now shows the logo.
- The catalog of extensions starts loading as soon as you open "Settings", and stays ready until you close the app. If you still have to wait, a bar shows how far it is. It now uses the full width of the window.

- Editing a page on a phone leaves much more room for the text. The links and buttons are on one row each that you can swipe, and the edit summary appears once you change something. "Points to improve" is a bar at the bottom: tap it to see the points on the whole screen. "Show" and the suggestions of the AI bring you back to the text. In "Assess articles" the whole screen now scrolls. [More about it](docs/manual/assessing-articles.md#one-article).
- The back button of Android goes back in WikiManitas: it closes what is open, and then goes to where you were before. On the start screen it leaves the app. Before, it always left the app. [More about it](docs/manual/android.md#the-back-button).
- More screens fit on a phone. A difference shows the new line below the old one instead of in two narrow columns, the log shows each edit as a block, and the buttons above "Vandalism", "Watchlist" and "Review" and the sections of "Settings" are on one row that you can swipe. With the phone on its side, there is room for the text. The next change in a list starts at its top.

### Fixed

- On Linux: an update for three known security problems in a library for D-Bus. Another program on the same computer could use up the memory of WikiManitas or cut it off from the rest of the desktop.
- Bot edits: while a task runs, you can rename every task, and remove or change every task except the one that is running. Before, you had to wait.
- "Review" and "Open the task" in "Scheduled tasks" go to the right step, also when the task was already open in a tab at another step.
- "Five small things" lost what it had found, and what the AI had worked out, when you closed the app. You now go on where you were. [More about it](docs/manual/five-small-things.md#going-on-later).
- A right-click on a button or an empty place no longer opens the menu of a web browser, with "Back", "Save as" and "Print". You still get it with Shift, in a text field and on an image. On selected text, the menu always has "Copy" now, also next to what an extension adds.
- On the Dutch Wikipedia, "Wikify" now also corrects the capital of a month in an infobox, and is told which dates are wrong, so that it does not overlook any.
- What "Find dead links" adds to a source now follows the way that source is written: no spaces before the | where the rest has none.
- If you did not give permission in the browser because it was the wrong account, that page now has a link to log out of Wikipedia. When you try again, you can log in with the right one.
- A redirect in "New article" no longer gets remarks about a missing introduction or category, and you can publish it without ticking that you checked the sources. The summary stays empty, so that the wiki fills it in.
- "Five small things" often found only four or fewer, because it took at most two of the same kind. It now looks further, and fills up with more of one kind. If there still are fewer than five, it says so.
- After a click on "Search" (before: "Go to") you can type right away. Before, you first had to click in the field.
- "Open link in new window" in the ordinary menu, which you get with Shift or with selected text, did nothing. It now opens a page of the wiki in a new window of the app, and another link in your browser. In the windows of Quarry and of the search on the web it opens your browser.
- An "AI chat" that starts with the address of a page is now called after that page, and no longer after the first part of the address. Point at the tab to see the whole question.
- A click in the sidebar of an extension or in a preview now closes "Search" and other open menus, as a click elsewhere does.

## 0.20.0 (2026-12-28)

### Added

- GitHub Copilot as a way to use AI, next to Claude Code and Codex. It works with every Copilot plan, also the free one. Install Copilot CLI and log in with `copilot login`. [More about it](docs/manual/using-ai.md#choosing-a-route).
- Two more free models at OpenRouter: Flint and Particle-1. When a free model is too busy, the app asks the next free one in the list by itself. [More about it](docs/manual/using-ai.md#choosing-a-route).
- "Software versions" on the Wikidata screen: new versions of programs that the Dutch website Tweakers writes about, next to what Wikidata has. The app looks up the day of release at the source, often GitHub. You check each one and save it, with its sources. The version it replaces stays, without its priority. If you want, the app looks every day by itself and shows on the start screen what is new. [More about it](docs/manual/wikidata.md#new-software-versions).
- "Find five with AI" in "Five small things": the AI works out all five, and you see them together on one page. Take away the tick where you do not agree, and publish the rest with one click. [More about it](docs/manual/five-small-things.md#with-ai).
- WikiManitas can open by itself when you log in to your computer. You switch that on in "Settings", under "General".
- "Back" and "Forward" at the top left, as in a browser. Alt+← and Alt+→ and the side buttons of a mouse do the same. [More about it](docs/manual/start-screen-and-tabs.md#back-and-forward).
- The AI can propose another title. In a new article you apply it with one click, and what you published already moves along with another click. In "Ask AI" and "AI chat" it can propose to move any page. [More about it](docs/manual/new-article.md#another-title).

### Changed

- An edit summary is optional everywhere, and so is the reason for moving a page.

## 0.19.0 (2026-12-28)

### Added

- "Five small things" on the start screen: choose a subject and get five small improvements, one at a time, with an explanation. Made for a first edit, and it uses no AI. Later you see which ones are still there. [More about it](docs/manual/five-small-things.md).
- "Check source" in the editor puts a sentence next to the text of its source, and names the numbers that are not in the source. If you want, the AI judges whether the source says it, for one sentence or with "Check the sources" for the whole article. [More about it](docs/manual/editing-a-page.md#does-the-source-say-this).
- "Other languages" in the editor shows which subjects and sources articles in other languages have and yours does not. The AI can also name facts, each with its source checked. [More about it](docs/manual/editing-a-page.md#what-other-languages-have).
- Agreements with the AI, for each wiki: write what it must always keep to, such as "Do not link the names of countries". They go along with every question about that wiki. You find them in "Settings", under "AI". [More about it](docs/manual/using-ai.md#agreements-for-each-wiki).
- With Claude Code you see how much of your Claude limit is used, for the 5 hours and for the week, before you start a round in Bot edits or Outdated sentences and in "Settings". From 80% on, it is also at the bottom of the window. Looking it up uses nothing of your limit.
- When something goes wrong inside the app, it writes that down in a file on your computer. "Settings" shows the last error under "About WikiManitas", so you can read it, change it and send it along with "Report a problem". Nothing is sent by itself.
- Extensions for Firefox and user scripts can work outside previews too. In "Settings", under "Extensions", you choose for each one where it works: previews, changes on your watchlist, the other screens of the app, and text fields such as the editor. For example, a middle click can close any tab, and an extension can look up the text that you selected in the editor. Until you choose, everything works where it did before.
- Customize the bar at the top, like in Firefox: right-click it and choose "Customize toolbar". Drag buttons to another place, take them out, or add buttons for the parts of the app. [More about it](docs/manual/start-screen-and-tabs.md#customize-the-bar).

### Changed

- The button "Publishing on" at the top right is now a switch, "Test mode", that is on or off. Switching it on works with one click; switching it off still asks you to confirm.

### Fixed

- OpenRouter: "Provider returned error" now comes with the real reason, and the name of the company that runs the model. When that company fails for a moment, the app asks again by itself, also with "Test the model".
- On Windows, the AI did not work when Claude Code was installed as a script (`claude.cmd`): Windows refused to start it.
- When you stop the AI, or it takes too long, Claude Code and Codex now stop completely. When they were started through a script, the real program could go on in the background and use up your limit. The same goes for your own programs and modules in Bot edits.

## 0.18.0 (2026-12-27)

### Added

- Conversations with the AI are kept, with their proposals and what you decided, also after you close the app. You don't have to ask again. The start screen shows proposals that still wait for you under "Continue", and AI chat has a list of earlier conversations. They stay on your computer until you delete them.
- New text that the AI proposes in the editor always comes with an "Apply" button, also when it is part of an answer, such as several versions to choose from.
- The button with your name opens a menu with your user page, talk page, contributions and watchlist. You switch accounts and log out in "Settings", under "Accounts"; the menu takes you there.
- The list of accounts in "Settings" is clearer: you see at a glance how you log in and whether it works. With more than one account, you choose below the list which one does the edits by hand and which one the bot edits.
- Tabs can be favourites. Right-click a tab and choose "Add to favourites"; it is then in the menu under your name, also after you close the tab.
- "Wikify" in the editor has the AI propose links to other pages, and wiki markup for plain text. Select a part of the text to do only that.
- "Have the AI check it too" in the editor also proposes an edit for each point it can solve, right away. You decide on each edit.
- When you apply an edit of the AI for a point to improve, that point is done, and it disappears from the list in "Assess and improve articles". Undoing the edit brings it back.
- When the AI adds a link to a page that does not exist or to a disambiguation page, you see a warning with that edit.
- *Link maintenance* has more places to start: pages with the wiki's template for dead links or in its category (such as "Wikipedia:Onbereikbare externe link"), also limited to a subject; pages that link to a website you enter; and pages linked from a wiki page, such as a work list. On the Dutch Wikipedia it also reads the work list of the WikiProject Linkonderhoud: websites with many dead links, and articles with many links. The app looks up the template and category on Wikidata, so this works on many more wikis than the fourteen it knew.
- Suggested pages with a dead link are now drawn at random from all of them, instead of from the first 500. You can add up to 500 at a time.
- IABot opens in a tab instead of a separate window. Above it you see which site you are on, so you know where you log in, with buttons to go back, refresh and open it in your browser.
- When a link that is marked as dead responds again, you see that with the proposal.
- After a restart, WikiManitas opens on the tab you were in, instead of on the start screen.
- In AI chat and with "Ask AI" in the editor, the AI can read web pages, such as a source or a search result. Before, it only saw titles and snippets. The addresses are under "What the AI looked at". It also reads PDF files, unless they only have scanned pages. It cannot read pages behind a login. If "Searches per sentence" is 0, it reads no web pages.

- The AI can have a page saved in the Wayback Machine without archive.org keys. The fields for them are gone from *Settings*, and the app deletes keys that you saved earlier.
- The app looks up the addresses in answers and messages of the AI, and warns you when there is no page. It already did that for edits.
- When you add the first footnote to a page, with the AI or with "Footnote", the app adds the list of footnotes the way that wiki does it, such as `{{Appendix}}` on the Dutch Wikipedia.
- "Ask AI" in the editor opens to the right of the text, over the full height of the page, so that the text keeps its room. Drag its edge to change the width, which the app remembers. In a narrow window it is still above the text.
- "Ask AI" in the editor has some common questions that you can ask with one click.
- "Ask AI" in the editor can change the edit summary when you ask for that, also when it has no edits for the text.
- "Clean up markup" turns external links in a sentence into footnotes, with the title and other details of the page.
- Points to improve are ticked automatically when your text no longer has the problem.
- Some extensions for Firefox now work in previews: Middle Click On Page Closes Tab, Double Click On Page Closes Tab, Delete Tab and Multi Links Plus. Install them with one click from "Settings", "Catalog"; the files come from addons.mozilla.org. Bookmarks and downloads of Multi Links Plus do not work. [More about it](docs/manual/settings.md#extensions).
- More extensions for Firefox work in previews: also those with a button and a popup, with items in the menu of a right-click (also on a tab or on their button), with user scripts of their own, with their own layout for a page, or made for the older Manifest V2. They can also use the internet, but only the websites that you see before you install them. [What works](docs/writing-extensions.md#extensions-for-pages).
- Extensions made for Wikipedia work in previews, such as Who Wrote That?, which shows who wrote which part of an article, and Wikipedia Peek, which shows the beginning of an article when you point at a link. They find the title and the tools around the text, and `mw` of MediaWiki. [What they get](docs/writing-extensions.md#extensions-for-wikipedia).
- Ten more extensions are in the catalog: ScrollKey, Translate Now, Swift Bookmarks for Diigo, Tab Center Reborn, Who Wrote That?, Wikipedia Peek, Entity Explosion, Wikimedia Commons Search, Resurrect Pages and Reverse Image Search. [What they do here](docs/manual/settings.md#extensions-for-firefox).
- When the panel of an extension lists the tabs, such as Tab Center Reborn, the app hides its own tabs. They come back when you close the panel.
- Extensions for Firefox can show a panel beside the page, open their own pages in a tab, have shortcuts, and change the picture on their button.
- An extension can let you log in at a website, such as Diigo, in a separate window of WikiManitas. You see that before you install it. It never gets your login at Wikipedia.
- User scripts can store settings with `GM_getValue`, use the internet with `GM_xmlhttpRequest`, bring other files with `@require` and `@resource`, and add items to the menu of a right-click.
- User scripts (`.user.js`) can be installed like extensions. Firepatrol is in the catalog: on your watchlist, M marks a change as patrolled and goes to the next one, and T thanks its author. [More about it](docs/manual/settings.md#user-scripts).
- The app remembers which edits you thanked somebody for, because you can do that once for each edit. The button then says "✓ Thanked".
- In a preview, Ctrl+click opens a link in your browser. Right-click a link to open or copy it.
- The AI can propose a change on Wikidata, such as a statement or a description. You check it and save it with one click.
- "Assess and improve articles" opens the editor right away, with the points next to the text. There you can also have the AI check the article, and "All right" takes you to the next one.
- When you close a tab, you go back to the tab you opened it from.
- The start screen is a fixed tab, "Home". It always comes first, stays in view and cannot be closed.
- When you open a redirect, the page it leads to opens, as on Wikipedia. "Edit the redirect" opens the redirect itself.
- Under "Continue" on the start screen, × takes something off the list that you are done with. Nothing is deleted, and it comes back when something changes.
- "Watchlist" is a new part of the app. It shows what changed on the pages you follow since your last visit, your notifications, and everything you follow. Below each difference is a preview of the page. You can mark as seen or read, thank, unwatch and open the editor. The start screen shows how much is new.
- On wikis that work with it, Fighting vandalism shows which changes are not patrolled yet, and "All right, patrolled" marks them. "Only what is not patrolled yet" hides the rest. Give a bot password the right to patrol changes for this.
- "All right & edit" in Fighting vandalism takes a change off the list and opens the page in the editor.
- The AI can write a query for Quarry: describe what you are looking for under "Make a query for Quarry". You check the query and run it yourself. If it fails, the AI can repair it.
- The AI can sort your watchlist: what you should check first comes at the top, and you can mark all routine changes as seen at once. It can also tick the pages that you may want to stop following.
- "Thank" asks you to confirm only the first time.
- The AI chat of a new article gets the complete wikitext, with footnotes and templates, instead of markers in their place. It can now improve and rename footnotes. The app still removes footnotes to sources that it does not know.
- In a new article, the AI gets far more of your sources: up to 240,000 characters together instead of 90,000, and of a long source everything instead of only the beginning. It can read the rest itself, and also other web pages and PDF files. Sources you added before are read again at your next question.
- In "Assess and improve articles", articles that are all right move out of the list, to "All right" below it. Unfold that to look at one again or to undo it.
- "Assess and improve articles" starts with one field: enter a title or address, press Enter, and the article opens with its points. The form for a list of articles is under "Several articles".
- "Points to improve" in the editor folds away to a strip at the edge when you click its heading, for example to make room for "Ask AI". The number of open points stays in view.
- "Ask AI" in the editor knows the points to improve of the article. Ask what is left, or have it work on them: a point is ticked when you apply the edit for it. If you ask, it also ticks points, opens them again or adds new ones.
- While the AI is thinking you see moving dots and how long it has been busy, in every AI chat.
- Pages without a proposal in Bot edits, such as skipped pages with a dead link that has no archived version, have an "Edit" button (B). It opens the page in the editor.
- When you write a new article, "Preview beside the text" shows the article next to your text and follows while you type, as in the editor. "Tools" hides the column with AI chat, sources and translation, or shows it again.
- You can publish a new article as any page: choose "Other page" under "Publish as" and enter the full title, such as a page under the user page of somebody else.
- Codex as a way to use AI, next to Claude Code. You need a paid ChatGPT subscription for it, Plus or higher, and log in with `codex login`. [More about it](docs/manual/using-ai.md#choosing-a-route).
- OpenRouter as a way to use AI: models of many makers, some of them free. You log in with your browser, without copying a key, and the app tests whether the model answers.
- Ollama as a way to use AI: a model on your own computer, free and without sending your questions anywhere.
- When you choose how to use AI, you see what each way costs.
- In the AI chat of a new article, the AI can add sources itself. The app reads the page first, and the source is then in your list.
- In the AI chat of a new article, "Accept" and "Do not accept" are right below the answer. In the difference you can take out single changes before you accept the rest.
- A new article always gets a category: the AI gives one that exists, and without one there is a field to add it. Publishing a new article or translation without a category asks you to confirm.
- Wherever you can take over something from the AI, a note reminds you to check everything yourself.
- The edit summary of an edit with AI text ends with `#AI`, on every wiki.

### Removed

- The Dutch translation of the manual. The [manual](docs/manual/index.md) is now only in English; the app itself is still available in Dutch.

### Fixed

- Clicking a Wikidata item in the log opens it in the app again.
- When you clicked "Cancel" in the browser while logging in, for example because it was the wrong account, you got an empty page and the app kept waiting. The page now says what to do, and the app lets you try again right away.
- Extensions with an id that Mozilla made up, such as `{0c8fbd76-…}`, can be installed. That is almost half of them.
- Extensions: items for the menu that an extension makes when it starts no longer disappear, and scripts of one extension can use each other's functions. A mistake in one script no longer stops the next one.
- The keys for tabs, such as Ctrl+Shift+T and Ctrl+W, also work after you clicked in a preview or in a page of an extension.
- The list of extensions in "Settings" shows their icons.
- Extensions: dragging a box around links works on the test page of Multi Links Plus. Before, nothing happened there.
- Extensions: on the options page of Multi Links Plus, the boxes under "Actions" no longer overlap.
- Extensions: a list of tabs, such as Tab Center Reborn, shows a picture for each tab: that of the wiki, of the extension or of WikiManitas.
- Extensions: colours in your own CSS for Tab Center Reborn now work. Before, the colours of the app replaced them.
- Extensions: the panel and the settings of Tab Center Reborn look as they do in Firefox. The icons are there, the panel has no empty edge and no needless scrollbar, and you can scroll to the button at the bottom of the settings.
- Previews show the categories of the page below the text, as on Wikipedia. When the layout of the wiki cannot be fetched for a moment, the app tries again, and the simple layout it falls back on now has a box around the footnotes of `{{Appendix}}`.
- In the AI chat of a new article, your question now goes into the conversation right away and the field is emptied. If something goes wrong, the question comes back in the field. "AI is thinking" no longer appears there while the app is busy with something else.
- The AI writes what happened instead of when it was announced, in new and existing articles. "Have the AI check it too" points out sentences that are only about an announcement.
- The AI uses bold only in the introduction, for the name of the subject and its synonyms, and no longer for terms elsewhere in an article.
- On the Dutch Wikipedia, a page whose `{{Appendix}}` has text of its own but no `{{References}}`, such as only the credit for a translation, now gets `{{References}}` in it with its first footnote. The footnotes used to appear below the box.
- A dead link that redirects to a general page of the site, instead of the page itself, is now recognised as dead. The app used to say that it responds again and that you could remove the mark.
- On the Dutch Wikipedia, "Wikify" also writes the names of months without a capital, except at the beginning of a sentence. "Clean up markup" did that for a full date, and now also for "in Februari 2014" and in tables.
- The outline of a new article on the Dutch Wikipedia ends with `{{Appendix}}` instead of the longer `{{Appendix|2={{References}}}}`, which shows the same.
- "Find dead links" skipped links inside `{{Appendix}}` and similar templates, and footnotes and marked links in infoboxes. Those pages said "No change needed". They are checked now.
- On the Dutch Wikipedia, `{{Dode link}}` behind a link now disappears when the link gets an archived version, as on other wikis. It used to stay, so the article kept its place in the category.
- An archive link that the AI found on a page no longer gets the warning that it does not come from the Internet Archive. The app now looks up whether the copy exists.
- Footnotes that the AI proposes, and those of a new article, say in which language the source is, such as `|taal=es` on the Dutch Wikipedia.
- "Clean up markup" also removes a space before a comma, full stop or other punctuation mark, and the spaces around the bar in a link such as `[[Mercury_(planet) | Mercury]]`.
- "Clean up markup" and the standard correction for blank lines also remove double spaces in the middle of a sentence. Edits of the AI no longer add double spaces, or spaces at the end of a line.
- "Clean up markup" moves the `=` signs in an infobox to just behind the longest name, when they are lined up too far to the right.
- "Clean up markup" leaves the space after an empty parameter of a template, such as `| result = `.
- "Clean up markup" writes `{{appendix}}` with a capital on the Dutch Wikipedia: `{{Appendix}}`.
- "Watch" in the editor knew only what you did in the app. It now shows whether the page is on your watchlist.
- "Clean up markup" puts a missing blank line above the categories.
- The address of a change that you open in your browser, such as with "View change", now has the title of the page in it, not only a number.
- "Clean up markup" and the standard correction for blank lines put the introduction on a line of its own when it stands right behind an infobox.
- The difference clearly shows an empty line that was added or removed, with a colour and the words "Empty line".
- When a redirect becomes an article, or the other way around, the difference shows the redirect on the first line, and no longer somewhere halfway the article.
- In a preview, "Open link in new window" in the menu of a link did nothing. That menu is now the one of the app.
- An edit of the AI that starts in the middle of a link no longer gives the warning "A link is not closed properly."
- An address that was already in an archive link on the page no longer counts as added by the AI, and a footnote with only an address that gets more details no longer counts as changed.
- The message "Your earlier edits have been restored." can be closed without discarding your edits.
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
- A detailed [manual](docs/manual/index.md), with recipes for find and replace.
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
- Bot edits: a new task is named after where its pages came from, such as "Category: Bridges" or "Coffee and 1 more". A task made with *Find dead links* is named after its pages. A name you typed yourself stays.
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
