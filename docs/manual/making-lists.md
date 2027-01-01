# Making lists

**What is it for?** In step 1 of a task you choose which pages your edits apply to. You can combine, filter and compare sources.

- [Getting pages](#getting-pages)
- [All sources](#all-sources)
- [Pasting titles or reading them from a file](#pasting-titles-or-reading-them-from-a-file)
- [Tidying the list](#tidying-the-list)
- [Sorting, splitting and exporting](#sorting-splitting-and-exporting)
- [Comparing lists](#comparing-lists)
- [Problem list](#problem-list)
- [Wikidata as a source](#wikidata-as-a-source)
- [Quarry](#quarry)
- [PetScan and PagePile](#petscan-and-pagepile)
- [A table of your own](#a-table-of-your-own)
- [Database dump](#database-dump)
- [What can go wrong?](#what-can-go-wrong)

## Getting pages

1. Choose a "Source", for example "Category".
2. Tick the "Namespaces". By default only articles are ticked. You can tick more, and "Also their talk pages" adds the talk pages.
3. Fill in what the source asks for, such as the name of the category.
4. Under "At most", choose how many pages you want. The default is 1000; the maximum is 1,000,000.
5. Click "Get".

The list appears on the right. Click "Choose edits" to go on. If the task has edits already, click "Start task": the app then makes proposals, and nothing is published until you approve it. While proposals still wait for you, the button is "Continue to reviewing".

Most sources accept **several names at once**, with `|` between them: `Bridges in London|Bridges in Paris`.

For a category you also choose the "Subcategory levels", from 0 to 100. Start low: a few levels down you often end up in very different subjects.

### What happens to the results?

If there is already something in the list, you choose what happens to the new pages:

| Choice | Result |
|---|---|
| "Add to the list" | they are added |
| "Keep only these in the list" | whatever is not in both disappears |
| "Remove from the list" | what the source finds disappears |

This lets you make combinations. All bridges without an infobox: first get the category, then get the pages with the template using "Remove from the list".

If the source finds more than your maximum, such a comparison would be wrong. The app then tells you to raise the maximum.

## All sources

### "By subject or title"

| Source | What you get |
|---|---|
| "Category" | pages in a category, with subcategories if you like |
| "Search" | what the wiki's own search finds. Everything that works there works here, such as `insource:"currently"` |
| "Titles containing" | titles with a particular word |
| "Titles starting with" | for example `List of` |
| "Random articles" | a random selection |
| "All pages" | in alphabetical order, from a title you choose |
| "Pages without links to other languages" | |
| "Disambiguation pages" | |
| "Pages with a property" | a technical property, such as `noindex` |

### "By links and use"

| Source | What you get |
|---|---|
| "Pages with a template" | where a template is used |
| "Links to a page" | pages that link to it |
| "Links to a page, also through redirects" | the same, including links that go through a redirect |
| "Redirects to a page" | |
| "Pages with a file" | where an image is used |
| "External link" | pages with a web address, for example `*.example.org`. To replace an address, [the app can make the list and the rule](recipes.md#18-replacing-a-web-address-everywhere) |

### "What is on a page"

| Source | What you get |
|---|---|
| "Links on a page" | all links |
| "Red links on a page" | only what does not exist yet. Useful for creating pages |
| "Links on a page to existing pages" | only what exists |
| "Categories of a page" | also without hidden categories, or only the hidden ones |
| "Files on a page", "Templates on a page" | |

### "Lists and edits"

| Source | What you get |
|---|---|
| "Problem list (wiki page)" | work that is listed on a wiki page: [see below](#problem-list) |
| "Wikipedia maintenance list" | one of the special lists, such as orphaned pages, double redirects or short pages |
| "My watchlist" | you must be logged in, with the right to view your watchlist |
| "Contributions of a user" | |
| "New pages", "Recent changes", "New files" | |
| "Protected pages", "All redirects" | you can start at a particular title |
| "Random redirects", "Users" | |
| "Errors from Check Wikipedia" | give the number of the error. The numbers are on checkwiki.toolforge.org |
| "Pages with likely spelling mistakes" | give a wiki page with `<Typo>` rules. The app searches for wrong words from it, other ones each time. Choose the same "Spelling list" in step 2. Rules for a part of a word, without `\b` on both sides, cannot be searched for |

### "Queries and files"

| Source | What you get |
|---|---|
| "Query on Wikidata" | [see below](#wikidata-as-a-source) |
| "Query on Quarry" | [see below](#quarry) |
| "Query on PetScan", "List on PagePile" | [see below](#petscan-and-pagepile) |
| "Table of your own (CSV)" | [see below](#a-table-of-your-own) |
| "Database dump" | [see below](#database-dump) |
| "Links on any web page" | titles from any web page, for example the output of a tool. With a pattern you can extract something else: the first group in brackets is the title |
| "Google, Bing or DuckDuckGo" | pages that a search engine finds on this wiki. Click "Open the search": the results open in a separate window. Then click "Add the pages from the window". For more results, go to the next page there and add again. Not on Android |

## Pasting titles or reading them from a file

Under "Paste titles", paste one title per line. A `[[link]]` or a full address works too. Click "Add". If you already have a list, you can also choose "Keep only these" or "Remove these".

"Open a text file" first puts the titles from a file (`.txt`, `.csv`, `.tsv` or `.list`) in the field, so you can see what you are adding.

## Tidying the list

In the list itself, each title has three buttons: "Move to the front" (↑), "Move to the end" (↓) and "Remove from the list" (×). With more than twelve titles you can also search the list.

Under "Filter list":

- **"Title contains (regex)"**: keep or remove titles that match a pattern. For example, `\(` finds all titles with a bracket.
- **"Waiting pages"**: keep or remove pages in the ticked namespaces, pages that do not exist, or redirects.
- **"Empty the list"**.
- **"Put back removed pages"**: if you removed too much, everything comes back, including proposals and drafts. This works for the last removal, until you close the app.

Under "Talk pages and redirects" you replace pages by their talk pages or the other way round, and redirects by their targets.

Pages you have already reviewed stay in the log.

## Sorting, splitting and exporting

- **"Sort alphabetically"** and **"Reverse order"**.
- **"Export list"** as "Wiki links", "Plain titles" or "Table (CSV)". The file goes to your downloads folder.
- **"Split into tasks"** divides a long list over several tasks with the same edits. Under "Pages per part" you choose how big they are (500 by default). You can make at most 100 tasks.
- **"Refresh these pages on the wiki"** has the wiki build the pages again, for example after a change in a template. The text itself does not change.

## Comparing lists

If you have more than one task, you see "Compare with another task". Choose the other task and what should happen:

- "Keep only pages that are also in it"
- "Remove pages that are in it"
- "Add all its pages"

## Problem list

A lot of maintenance work is kept on a wiki page: a list of articles and what is wrong with them. The app can use such a page as a to-do list.

1. Choose "Problem list (wiki page)" and give the title or address. If you only want one section, fill in "Only under this heading (optional)".
2. Click "Get list". The app takes the first link of each line with `*` or `#`, and of each table row. It skips lines that are struck through.
3. The rest of the line appears as "Problem" when you review. It also goes to the AI, for example with the instruction "Solve the problem mentioned if you can do so with certainty".

Later, "Update list" adds new items and removes items that have disappeared and that you had not handled yet.

Once the work is published, you can tick it off on the wiki page itself, with "Remove from the list" or "Strike through". The app makes a proposal for that, which you approve yourself.

## Wikidata as a source

Choose "Query on Wikidata" and write conditions, with `;` between them:

| Condition | Meaning |
|---|---|
| `P27=Q145` | property P27 (country of citizenship) has the value Q145 (United Kingdom) |
| `P31*=Q5` | the value, or a subclass of it |
| `P18=` | property P18 (image) is missing |

So `P31=Q5; P27=Q145; P18=` gives British people without an image. At least one condition needs a value. The query returns at most 50,000 pages. If you know SPARQL, you can write your own query instead.

## Quarry

Quarry is a Wikimedia site where anyone can search a copy of the database with SQL. You don't need to know SQL yourself.

### Using an existing result

1. Choose "Query on Quarry" and paste the address or number, such as `https://quarry.wmcloud.org/query/12345`.
2. Click "View result". You see when the query was run, which database it is about and which columns it has.
3. Check that the right column is chosen under "Column with the page". The app recognises `page_title` by itself, and `page_namespace` as the namespace.
4. Click "Get list".

You see the other columns when you review. You can also use them in your edits, with `%%quarry:column%%`, where `column` is the name of the column: in rules, template values, categories, fixed text and the AI instruction. If a page has no value there, that edit is left out for that page. If a page occurs more than once in the result, the first row counts; when you review you see at most ten rows.

### Making your own query

1. Open "Make a query for Quarry".
2. Fill in a category and choose "Which articles?": "Without an image", "Without a Wikidata item", "Shorter than a number of bytes", "Not edited for a number of years", "With a particular template", "With red links" or "With links to disambiguation pages". Subcategories are not included.
3. Click "Make query" and then "Run on Quarry". Quarry opens in a separate window, with everything filled in.
4. Log in there with your Wikimedia account and click "Submit Query" yourself. The app never clicks for you and does not see your password.
5. When the query has finished, the result is in the app.

### Having the AI write a query

If you use AI, you can describe in your own words what you are looking for:

1. Open "Make a query for Quarry" and write it under "Describe what you are looking for", such as "articles about Belgian politicians without an image, longest first".
2. Click "Have the AI write a query". The AI looks up the names of categories and templates on the wiki, and explains what the query finds. The app warns you about names that do not exist and about columns that are no longer in the database.
3. Read the explanation and check the query. You can change it yourself, or change your description and click "Have the AI change this query".
4. Click "Run on Quarry" and go on as above. If the query fails there, "Have the AI repair the query" passes the error on to the AI.

The AI can make mistakes: look at the first few pages of the result before you use the list. The database has no text of pages and no statements of Wikidata, so the AI cannot search for those here.

Good to know:

- What you run on Quarry is public there, under your username.
- If the query belongs to somebody else, first click "Fork" on Quarry to get your own copy.
- "Run again on Quarry" gets fresh data. The app warns you when a result is more than thirty days old.
- If the query is not filled in, use "Copy query" and paste it yourself.

## PetScan and PagePile

[PetScan](https://petscan.toolforge.org/) is a tool that combines categories, templates, links and Wikidata. [PagePile](https://pagepile.toolforge.org/) keeps lists that other tools make.

- **"Query on PetScan":** the PSID of a query that you ran there, or its whole address. The app runs the query again and takes the pages.
- **"List on PagePile":** the number or the address of the list.

Good to know:

- You choose the namespaces there, not in the app.
- A list with items on Wikidata becomes a list of the pages of this wiki. The app says how many items have no page here.
- A list for another wiki is refused, because the same title is another page there.
- The app takes at most the number under "At most", and says so if there is more.
- PagePile does not keep the pages of every old list. Then the app says that they are no longer there.
- The app refuses a result with more than 200,000 rows.
- You can't tick off work as with a problem list.

## A table of your own

Do you have a spreadsheet with a page on each row, and data for that page behind it?

1. Save the spreadsheet as CSV. The first line must have the names of the columns.
2. Choose "Table of your own (CSV)" and click "Open a table". Commas, semicolons, tabs and `|` between the columns all work.
3. Check the "Column with the page" and click "Get list".

You see the other columns when you review. In your edits, `%%csv:column%%` gives the value for that page: in rules, template actions, categories, files, fixed text, the edit summary and the AI instruction. An edit without a value for a page is left out. In "Text at the start" and "Text at the end", one empty cell simply stays empty, so you can make whole new pages from a table.

If a page has several rows, the first one counts.

## Database dump

A dump is a file with the text of all pages. You can search it without putting any load on the wiki, also with patterns that the wiki's search cannot handle.

1. Choose "Database dump". "View the dumps of ..." opens the download page of your wiki, such as <https://dumps.wikimedia.org/enwiki/>. You need a file with "pages-articles" in its name. There is no need to unpack it.
2. Click "Choose file".
3. Fill in at least one condition, such as "Text contains" or "Title contains". With "Regular expressions" they are patterns.
4. Click "Search dump". This can take a while.

More options:

- **"Only pages that this task would change"** tries your edits on every page in the dump. That gives you a list without pages where there is nothing to do. Set up step 2 first.
- **"Ignore comments in the text"** skips whatever is between `<!--` and `-->`.
- **"More conditions"**: the date of the last edit, and the number of characters, words or links.

A dump is always a little older than the wiki. That doesn't matter: for a proposal the app fetches the current text.

## What can go wrong?

- **"Enter a value first."** The source needs a name or search term.
- **The list is shorter than expected.** Look at "At most" and at the ticked namespaces.
- **The watchlist does not load.** Your bot password lacks the right to view your watchlist.
- **"No list found. The app reads lines with * or # and table rows that contain a link."** The problem list has another form. Copy the titles to "Paste titles" yourself.
