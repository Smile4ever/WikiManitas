# Features

What WikiManitas can do, by area. How to use it is in the [README](../README.md); changes per version are in the [changelog](../CHANGELOG.md). A detailed manual in Dutch is in [handleiding.md](handleiding.md).
Not every part works on every wiki: see [Per wiki](#per-wiki) at the end.

## Bot edits

### Tasks

- A list of your tasks with their first pages and how many proposals are waiting for you; each tab holds one task
- A new task is named after where its pages came from; click the title to rename it
- Copy, export, import or remove a task

### Lists

- Random articles, or pages from a category (with subcategories), search, template, links, external link, contributions, title prefix, new pages, recent changes, watchlist or maintenance list; or pasted titles and addresses
- Wikidata: conditions such as `P27=Q31; P18=`, or your own SPARQL query
- Problem list: a wiki page with work to do. The rest of each line is shown while reviewing and goes to the AI; published pages can be ticked off on the wiki page
- Quarry: the latest result of a query or one particular run, with its date, database and size before you use it
  - choose the table and the column with the page; add to the list, or keep or remove the pages in the result
  - the other columns are shown while reviewing, and `%%quarry:column%%` puts their values into your edits
  - runs a query in Quarry's own window: you log in and click there, and the result comes back into the app
  - makes ready-to-run queries per category: without an image or a Wikidata item, short, not edited for years, with a template, with red links or links to disambiguation pages
- Database dump (`pages-articles`), without unpacking it first
- Each source can add to, narrow or shorten the list; compare with another task, sort, split and export
- Put back what you last removed from a list, with proposals and drafts, until you close the app

### Edits

- Find and replace, plain or with regular expressions, with conditions, repetition and sub-rules
- Categories: add, remove and replace
- Templates: rename, and set, rename or remove parameters. `%%wikidata:P569%%` fills in a value from Wikidata
- Files: replace or remove
- Links to disambiguation pages: choose the right page for each link
- Dead links: add an archived version from the Wayback Machine
- Clean-up of headings, links, spaces (also in templates) and double words
- An instruction for the AI
- AutoWikiBrowser: import of normal find-and-replace rules and of `<Typo>` rules; `$1`, `${name}`, `%%title%%`, `%%pagename%%`, `%%fullpagename%%` and `%%namespace%%` work

### Reviewing

- Difference, preview and edit summary for each proposal; approve, change or reject with the mouse or the keyboard
- Drafts are kept when you switch pages or close the app
- When there is nothing to review, the screen says what the next step is
- *Insight* shows per rule how often you approved, changed, rejected or reverted it
- Your reasons for rejecting go to the AI as examples (can be turned off per task)
- Revert one page, or everything a task published

## Vandalism

- Recent changes of all articles or your watchlist, sorted by Wikimedia's risk score; fetched when you open the tab or choose another source, and can be updated every minute
- Optional explanation by the AI
- Reverting covers all consecutive changes by the same user, and only works if nothing changed in between
- Undo your last revert right away, or an older one from the *Log*
- Put back a change you marked as all right by mistake
- A message to the user, which you read and send yourself
- Edit the page instead of reverting it; when the AI suggests a correction, one click has it worked out in the editor, where you choose what to apply and publish it
- Thank a user for a good edit, with Wikipedia's own thanks
- A warning when you already reverted the page within 24 hours

## Links

- Checks links in citation templates and, if you want, plain links and bare footnotes. A site that doesn't answer is reported, not changed
- Recognizes domains that are for sale, and only adds an archived version from around the access date
- Suggests pages when you have no titles: marked with a dead link (nl and en), random, about a subject, from a category, your recent edits or your watchlist
- InternetArchiveBot in its own window, with the titles filled in; afterwards, see which pages changed

## Editing one page

- Editor with find and replace, difference and preview; Ctrl+Z also undoes what a tool did, and Ctrl+S saves your draft without publishing
- *Template*: fill in parameters with explanation, required fields and choices from TemplateData, or the names from the template's code
- *Wikidata*, *Clean up markup*, *Repair dead links* and *Ask AI*
- The AI never changes the text by itself: you see each edit apart and choose whether to apply it
- *Ask AI* is a conversation per page: refer to earlier questions, answers and edits, until you close the app
- If someone edits the page in between, your text stays and is compared with the newest version
- Create a page that doesn't exist yet

## Articles

- *Assess and improve articles*: paragraphs without a footnote, outdated sentences, a short introduction, long paragraphs, maintenance templates, and a missing image, infobox, category or Wikidata item; optionally the AI's view of neutrality, structure and readability
- *New article*: AI chat, your own writing and translated sections in one text. Invented footnotes are removed, and numbers that are in no source are reported
- Translating: links, categories, files and citation templates are converted without AI; you translate each section yourself or start from an AI draft, and tick it off after comparing it with the original
- *Outdated sentences*: finds phrases like "currently" in your categories or a dump, and proposes an updated version

## Wikidata

- Check a list of articles for a missing item, Dutch label or Dutch description, and fill them in line by line
- See each value with its date and source, and insert it with the source as a footnote. "Imported from Wikipedia" doesn't count as a source
- Compare an infobox with the item and choose which side to change
- Add a statement with a date and a source from the article's footnotes. A source is required, except for images, "instance of", the official website and identifiers
- Give a newer number priority over an older one, which stays
- Make a new item, after choosing what kind of subject it is and seeing possible duplicates
- Not possible: coordinates, dates before 1583, and numbers with a unit WikiManitas doesn't know

## AI

- Claude Code (`claude -p`) or the Anthropic API, with your own login or key. The API can take over when Claude Code reaches its limit (off by default)
- Claude Code only gets web search: no files, commands, hooks or MCP servers
- An edit only counts if the old text occurs exactly once on the page
- A limit per run in tokens or dollars

## Safeguards

- Nothing is saved without a click, one page at a time, with an adjustable pause between bot edits
- A page or item that changed in the meantime isn't overwritten
- A message on your bot's talk page stops all saving until you mark it as read
- Pages with `{{nobots}}` or `{{meebezig}}` (Dutch for "in use") are skipped
- Test mode publishes nothing
- A failed save stays on the screen until it succeeds or you close the message
- *Log*: everything published from the app, by type or search, with the page, the change and a button to revert. New Wikidata items, messages and edits by InternetArchiveBot can't be reverted there

## Tabs

- Every part opens in a tab, and your tabs return after a restart
- The start screen lists what you can continue with: tasks and outdated sentences to review, and pages, articles and translations you did not publish yet
- Right-click a tab to refresh, duplicate or close it, to close the others, or to move all tabs to the side or back to the top
- Drag tabs into the order you want, or use Ctrl+Shift+Page Up and Page Down
- F5 or Ctrl+R refreshes a tab (in bot edits only Ctrl+R: there, F5 calculates proposals)
- Reopen the tabs you closed last
- Right-click a link in the text, or a page in a list, to open it in a new tab or in your browser
- Right-click a file name to open the image in your browser
- Only the visible tab is loaded, so many tabs use little memory

## New versions

- Looks on GitHub once a day for a newer version and links to it (can be switched off)

## Per wiki

| Part | Any Wikimedia wiki | The wiki in *Settings* (normally nl.wikipedia.org) |
|---|---|---|
| Bot edits, vandalism, single pages, template help, InternetArchiveBot | yes | yes |
| Wikidata values in the editor | yes | yes |
| Writing to Wikidata, comparing an infobox | no | yes |
| Assessing, new articles, translating, outdated sentences | no | yes |
| Finding dead links itself, corrections for Dutch text | no | yes |
| Risk score for vandalism | Wikipedias only | yes |
