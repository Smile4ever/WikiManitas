# Changelog

What changed in each version of WikiManitas. The newest version is at the top.
Everything WikiManitas can do now is listed in [docs/features.md](docs/features.md).

## 0.13.0 (not released yet)

### Added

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
- *Fighting vandalism*: thank a user for a good edit.
- *Fighting vandalism*: undo your last revert with one click, or an older one from the *Log*.
- *Log*: filter by type.
- Ctrl+S saves your changes in the app, everywhere you edit something: settings, tasks, pages, sentences, articles and translations. It never publishes.
- Clean-up: even out the spaces in templates with one parameter per line.
- *New article* and *Translation*: a *View* button opens the page you published.

### Changed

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

### Fixed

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
