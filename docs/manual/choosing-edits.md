# Choosing edits

**What is it for?** In step 2 of a task you choose what should happen on each page. You can combine everything.

- [How the screen works](#how-the-screen-works)
- [Spelling list](#spelling-list)
- [Disambiguation pages](#disambiguation-pages)
- [Standard corrections](#standard-corrections)
- [Dead links](#dead-links)
- [AI instruction](#ai-instruction)
- [Templates and files](#templates-and-files)
- [Categories and fixed text](#categories-and-fixed-text)
- [Keywords](#keywords)
- [Your own program or module](#your-own-program-or-module)
- [Skipping or creating pages](#skipping-or-creating-pages)
- [Summary](#summary)
- [Trying out rules](#trying-out-rules)
- [The order](#the-order)
- [What can go wrong?](#what-can-go-wrong)

## How the screen works

You can open and close each part. The parts you use are marked. When you change something, step 2 says "(not saved)". Click "Save" or press Ctrl+S.

Ready? Click "Start task". That saves your changes and [calculates the proposals](tasks.md#calculating-proposals) in step 4, where you review them.

Find and replace has a [chapter of its own](find-and-replace.md).

## Spelling list

Some wikis keep a page of common mistakes, in lines that start with `<Typo`.

1. Fill in the title of that page.
2. Click "Load". You see how many rules there are. Rules that don't work here are skipped and counted. If you have the rules in a text file, bring them in with "Import rules or task".
3. Later, "Update" gets the latest version.

The spelling list never touches templates, footnotes, link targets or quotations. If a "mistake" is in the title of the page itself, it is probably a name, and the app leaves that rule out there.

## Disambiguation pages

A link to a disambiguation page does not take readers where they want to be. Tick "Resolve links to disambiguation pages". When you review, you then see each link with its sentence and the possible pages. You choose one, remove the link, fill in another page, or leave it as it is.

- "Let the AI propose a choice for each link": only titles that are on the disambiguation page count.
- "Only these disambiguation pages, one per line": to finish one of them completely. In step 1, get the pages with "Links to a page".

## Standard corrections

These are ready-made improvements. "(cosmetic)" means that only the wikitext changes, not what the reader sees. By default a task skips pages with only cosmetic changes, because many wikis don't want such edits.

**Links and web addresses**

- "Repair double brackets around external links"
- "Repair web addresses such as http//a.org and http://http://a.org"
- "Repair archive links: an archive in another archive, a space in the address, or no address": for links to the Wayback Machine. [What it does](recipes.md#20-repairing-broken-archive-links)
- "Turn full Wikipedia addresses in the text into ordinary links" ¹
- "Readable links: [[Mercury_(planet)]] becomes [[Mercury (planet)]]" (cosmetic)
- "Simplify links: [[Mercury|Mercury]] becomes [[Mercury]]" (cosmetic); it also removes the spaces in [[Mercury | planet]], and [[Mercury|''mercury'']] becomes ''[[mercury]]''
- "Remove links of a page to itself"
- "Repair links and tags: [[Mercury||planet]], [[ Mercury ]], empty links and templates, \<strike>"
- "External links as a list"

**Footnotes and sources**

- "Remove space between punctuation and footnote"
- "Footnotes after the full stop or comma" ³
- "Merge identical footnotes": only if everything is the same, also the page number. [How it chooses](editing-a-page.md#the-same-footnote-more-than-once)
- "Add a list of footnotes if the page has footnotes without one" ² ³
- "Citation templates: remove empty double parameters, complete www. addresses"
- "English dates in citation templates: 3 May 2009 becomes 2009-05-03" ³
- "Write ISBN so that it becomes a link: ISBN-13: 978… becomes ISBN 978…"

**Text**

- "Dates: no zero in front of the day, and the usual capitals in names of months" ³
- "English dates: 3rd of March 2009 becomes 3 March 2009" ²
- "Remove double words such as 'the the'" ³
- "Title in bold in the first sentence" ²
- "Remove a space before a comma, full stop or other punctuation mark": not before ; : ? and ! in French, where that space belongs there
- "Degree signs: 20 ºC becomes 20 °C"
- "Periods with a dash: 1990-1995 becomes 1990–1995" ² ³
- "No line break between a number and its unit: 5&amp;nbsp;km" (cosmetic) ²

**Categories**

- "Remove duplicate categories"
- "Replace identical sort keys in all categories with DEFAULTSORT" (cosmetic)
- "Tidy categories: spaces, capitals, and sort keys that DEFAULTSORT already gives" (cosmetic) ²
- "Sort key and categories at the end of the page" (cosmetic) ²

**Markup**

- "Repair faulty line breaks such as \</br>"
- "Bold and italics in wikitext instead of \<b> and \<i>" (cosmetic)
- "Ordinary characters instead of codes: &amp;eacute; becomes é" (cosmetic)
- "Names of namespaces in the language of the wiki, instead of File, Image and Category" (cosmetic)
- "Even out spaces around headings" (cosmetic)
- "Even out spaces in templates with one parameter per line" (cosmetic)
- "Remove superfluous blank lines, double spaces and spaces at the end of a line" (cosmetic); it also puts a missing blank line above the categories

¹ Only on Wikipedias.
² Not included in the "Clean up markup" button of [Editing a single page](editing-a-page.md), because not every wiki wants this. You choose it for each task.
³ Only on wikis where this is the custom and the app knows the language. On the French Wikipedia, for example, the footnote comes before the full stop and years have a hyphen. The list only shows what suits the wiki of the task.

The corrections follow the wiki: 03 mei 2009 becomes 3 mei 2009 in Dutch and 3 Mei 2009 in Indonesian, and the list of footnotes is `{{Appendix}}` on the Dutch Wikipedia and "References" with `{{Reflist}}` on the English one. The app knows the customs of the Wikipedias in Dutch, English, German, French, Spanish, Italian, Portuguese, Polish, Swedish, Russian, Japanese, Chinese, Arabic and Indonesian. On any other wiki the app learns the customs the first time you use it: it asks the wiki for its names, and counts in fifty of its articles how they write footnotes, dates and dashes. What the articles do not agree on is left out.

## Dead links

"Standard corrections" also has two boxes for dead links. They make calculating slower and work on every wiki.

- **In citation templates:** the template gets an archive link, an archive date and, where the wiki has one, a mark that the address is dead. The names are those of the wiki, and the spelling and the notation of the date are those of the article: `archiefurl`, `archiefdatum` and `dodeurl=ja` in `{{Citeer web}}` on the Dutch Wikipedia, `archive-url`, `archive-date` and `url-status=dead` in `{{Cite web}}` on the English one.
- **Plain external links:** links in square brackets and footnotes with only an address. These get the archive template of the wiki, such as `{{Webarchive}}`, `{{Wayback}}` or `{{Webarchiv}}`. On the Dutch, French and Polish Wikipedia, the archive link takes the place of the address.

On a wiki whose templates the app does not know, it only repairs templates with an English name, such as `{{Cite web}}`, and plain links. A template that marks the link as dead, such as `{{Dead link}}`, disappears when there is an archived version. If a marked link responds again, you see a note, so that you can check it and remove the mark.

What counts as dead?

| What the app sees | What it does |
|---|---|
| the site says that the page does not exist (HTTP 404 or 410) | looks for an archive link and fills it in |
| a deep address redirects to a home page or error page, several links redirect to the same general page, or a link that is marked as dead redirects to a page about something else | fills in an archive link, with a warning to check it |
| the domain is for sale | only uses an archived version from around the access date; otherwise a message |
| the certificate of the site is of another site or has expired, so that a browser warns visitors | fills in an archive link, with a warning to check it |
| the site does not answer | fills in an archive link, with a warning to check it: the site may be back later |
| the site refuses the app, or has an error of its own | no change. If nothing else changes on the page, the reason names the link |
| there is no archived version | a message, no change |

The app is strict about a domain that is for sale, because it may have belonged to somebody else in the meantime. Do you know that a website is gone? Enter it in "Only links to this website, also if something still responds there". The app then does not visit it, and only looks for archived versions: see [A website that is gone](recipes.md#19-a-website-that-is-gone). It checks the first sixty links on each page. The archived versions come from the Wayback Machine.

## AI instruction

Write in plain language what the AI should do on each page. For example: "Replace words such as 'recently' with a year if the footnote mentions that year. Change nothing else."

- The AI returns separate replacements. You see every change before it is saved.
- A change only counts if the old text occurs exactly once on the page.
- "Let the AI learn from what I rejected or edited in this task": the six most recent ones go along as examples.
- Very long pages are too long for the AI. You then get a message.
- Saving automatically is not possible with an AI instruction.

How to set up AI and what it costs is in [Using AI](using-ai.md).

## Templates and files

Click "Add template action" and choose an action:

| Action | Result |
|---|---|
| "Add template if missing" | puts it at the top. Write the parameters as `class=stub\|importance=low`. On a talk page it goes below the other templates, or in the banner shell of WikiProjects. If the template is there already, only missing or empty parameters are filled in |
| "Fill in parameter if empty" | existing values stay |
| "Always set parameter" | overwrites what was there |
| "Rename parameter" | the value stays. If the new name already exists, nothing happens |
| "Remove parameter" | |
| "Rename template" | only the name in the text |
| "Remove template" | with everything in it |
| "Substitute template" | puts `subst:` in front of it |

**Other names:** if a template is known by several names, write them with `|` between them: `WikiProject Food|WP Food`. The action then works on all of them.

**A value from the same template:** `%%param:year%%` gives the value of the parameter `year`. With a pattern behind it you get a part: `%%param:date:(\d{4})%%` takes the year from a date. If there is nothing to fill in, that template is left alone.

### The class of an article

On the English Wikipedia, the talk page says how good an article is: its class, such as Stub or B. With `class=%%class%%` in a template action on talk pages, the app fills it in. It looks at this, in this order:

1. If the banner shell already has a class, the parameter is left out. The other templates inherit that class.
2. If other templates on the talk page have a class and agree, that one is used. If they do not agree, the parameter is left out.
3. A disambiguation page becomes "Disambig", an article called "List of…" becomes "List", and an article with a stub template and at most 500 words becomes "Stub".

Otherwise the class is not certain, and "Add template if missing" adds the template without it. The other template actions then do nothing. Redirects never get a class.

**An estimate:** `%%class:estimate%%` does the same, and otherwise asks a model of Wikimedia. That works only on the English Wikipedia, and gives Stub, Start, C or B: people decide about higher classes. The model looks at things such as length, headings and footnotes, not at whether the text is right. So every estimate comes with a warning, and "Save automatically" leaves those pages for you.

### Reading templates, and files

The app reads templates by their brackets, so templates inside templates are handled correctly too. That is safer than a regular expression.

**Files:** write `Old.jpg > New.jpg`, one per line. This works in images, galleries and template parameters. Leave the part after `>` empty to remove the file. Write `<!--` there to put it in a comment.

## Links to a site

Under "Remove links to these sites", write one site per line, such as `example.org`. That covers its subdomains too. With `example.org/shop` only that part of the site counts.

- A footnote that only has such a link disappears, with the places where it is used again. A footnote with another source as well stays, without the link.
- A list item or citation template that is only about the link disappears.
- In running text, the words of the link stay.
- A heading below which nothing is left disappears.
- Comments and `<nowiki>` are left alone.

To find the pages, use the source "External link" with `*.example.org`. Look closely while reviewing: a sentence may now need another source.

## Categories and fixed text

- **"Add, one per line"**: the sort key comes after `|`, for example `Writers|%%key%%`.
- **"Remove, one per line"**.
- **Replace:** `Old > New` on each line. You can also paste lines from a page where categories are discussed: `* [[:Category:Old]] to [[:Category:New]]`. With only one category in the line, it is removed.
- **"Text at the start"** and **"Text at the end"**: added to every page. With "Put the text at the end before the categories" it goes in the right place in an article.

## Keywords

The app replaces keywords by a value for each page. They work in rules, categories, template values and fixed text.

| Keyword | Becomes | On `Talk:London/Archive` |
|---|---|---|
| `%%title%%`, `%%titel%%`, `%%fullpagename%%` | the full title | Talk:London/Archive |
| `%%pagename%%` | without the namespace | London/Archive |
| `%%basepagename%%` | without the last part | London |
| `%%subpagename%%` | only the last part | Archive |
| `%%namespace%%` | the namespace | Talk |
| `%%key%%` | sort key, such as "Einstein, Albert" | |
| `%%server%%`, `%%servername%%`, `%%scriptpath%%` | address of the wiki | |
| `%%datum%%` | today's date in the language of the wiki, such as 3 mei 2026 | |
| `%%wikidata:P569%%` | value from Wikidata, with a link | |
| `%%wikidata:P569:text%%` | value from Wikidata, without a link | |
| `%%quarry:column%%` | value from a [Quarry](making-lists.md#quarry) result | |
| `%%csv:column%%` | value from [a table of your own](making-lists.md#a-table-of-your-own) | |
| `%%class%%`, `%%class:estimate%%` | on talk pages: [the class of the article](#the-class-of-an-article) | |
| `%%param:name%%` | only in template actions: another parameter of the same template | |

If Wikidata has several values, the most recent one counts, or the one that has not ended. If Wikidata has nothing or the app cannot choose, the action is left out for that page.

## Your own program or module

If rules can't do something, a program on your computer can.

> A program or module runs with your rights, so it can do everything that you can. Only use something you understand and trust.

### Program

Under "Program", fill in the program and the "Arguments". For each page it gets the wikitext as input and returns the new wikitext, in UTF-8. An example in Python:

```python
import sys
sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8")
text = sys.stdin.read()
new = text.replace("definately", "definitely")
if new == text:
    print("skip: nothing to do", file=sys.stderr)
else:
    print("summary: spelling", file=sys.stderr)
sys.stdout.write(new)
```

Program: `python`. Arguments: `"C:\scripts\edit.py" "%%title%%"`.

- A line `skip: reason` in the error output skips the page. `summary: text` describes the edit.
- If the arguments contain `%%file%%`, the app puts the text in a file, fills in its path there, and reads the file again afterwards.
- A program gets 60 seconds per page.
- If a title contains a character that a command line (such as cmd or PowerShell) could run as a command, the app does not start the program.
- The app never takes over a program from a file you import.

### Module for AutoWikiBrowser

If you have a module in C# or Visual Basic, paste the code in "Module for AutoWikiBrowser (C# or Visual Basic)" and tick "Run this module on every page".

- "Try out" shows mistakes in the code, with the line number.
- A C# module can use the most common functions of AWB itself (WikiFunctions). For other ones, and for Visual Basic, start with a line that says where that file is, such as `// reference: C:\AWB\WikiFunctions.dll`. See [Modules](coming-from-autowikibrowser.md#modules).
- Expect about one extra second per page.
- On Windows this works right away. On macOS and Linux, PowerShell has to be installed.

## Skipping or creating pages

Under "Skip pages" you decide which pages are left out.

**By text:** "Only if the page contains this" and "Not if the page contains this". Three boxes go with these: whether they are regular expressions, whether they are case sensitive, and whether the app looks in the result instead of the old text.

**By template:** in a new task, "With one of these templates, one per line" already lists "In use" and "Under construction". On the Dutch Wikipedia it lists the names used there, and on other wikis the list starts empty.

**By size and time:** "Edited by someone else in the last hours", "Shorter than (characters)" and "Longer than (characters)". Zero means no limit.

**By kind of page:** redirects, disambiguation pages and "Skip pages without links". The first two are on by default. The wiki itself says which pages are disambiguation pages.

**By result:**

| Box | When it is useful |
|---|---|
| "Skip if there are only minor or cosmetic changes" | on by default |
| "Skip if there are only standard corrections" | if those are only a side issue |
| "Skip if find and replace changed nothing" | if your rules are the purpose |
| "Skip if the spelling list changed nothing" | |
| "Skip if only spaces and line breaks change" | |
| "Skip if only capitals change" | |
| "Skip pages in which Check text finds no mistakes" | to see only pages with mistakes in the markup |

**Pages with `{{nobots}}`** are skipped. Only turn that off if you are allowed to. Pages with `{{in use}}`, or its name in several other languages, are always skipped.

**Creating pages:** under "Pages that do not exist", choose "Create them too" or "Only create pages, skip existing ones". The text comes from "Text at the start" and "Text at the end".

## Summary

Under "Edit summary" you write what will be shown with the edit on Wikipedia. `%%actions%%` becomes the list of changes made. If you leave the field as it is, it will say something like "definately → definitely". You can combine the two: `Spelling: %%actions%%`. With "Mark as minor edit" every edit is minor.

## Trying out rules

At the bottom you can try the task without saving anything.

1. The first page from your list is already filled in. For another page, click one of the titles after "From your list:", or fill in a "Page title" and click "Get the text of this page". You can also type some text yourself under "Example text".
2. Click "Try out".
3. You see the difference, the edit summary and any warnings, or the reason why the page would be skipped.

Dead links, disambiguation pages and the AI instruction are not included here.

## The order

The app carries out everything in this order. Each step works on the result of the one before:

1. program, then module
2. rules under "Find and replace"
3. spelling list
4. standard corrections
5. template actions, then files
6. categories: replace, remove, add
7. text at the start, then text at the end
8. rules with "Only after all other steps of the task"
9. dead links
10. AI instruction
11. links to disambiguation pages

## What can go wrong?

- **Every page is skipped.** Often a box is ticked that doesn't fit, such as "Skip if find and replace changed nothing" when there are no rules. The app warns you about that in red.
- **"The program did not finish within 60 seconds."** The program may be waiting for input. Have it read the text from standard input.
- **"The program did not give back UTF-8 text."** Set the output of your script to UTF-8.
