# Recipes

How do I...? Common tasks from start to finish. Use test mode the first time.

## Ready-made tasks

For ten of these recipes the app makes the task for you. Go to "Tasks" and click "New task": they are under "Ready-made tasks". Or type part of the name in "Search" (Ctrl+P).

1. Choose what you want to do, and fill in the fields.
2. Click "Find pages and make the task". The app looks for the pages, at most 1000, and the task opens with the list. The source is filled in as well, so you can get more pages with "Get".
3. Look at the edits in step 2 if you like: it is an ordinary task, and you can change everything.
4. Click "Start task" and review the proposals. Until you click that, nothing is calculated, and nothing is published by itself.

| Ready-made task | Recipe |
|---|---|
| "Correct a spelling mistake" | [1](#1-correcting-a-spelling-mistake-on-all-pages) |
| "Replace a web address" | [18](#18-replacing-a-web-address-everywhere) |
| "Rename a category" | [2](#2-renaming-a-category) |
| "Rename a template parameter" | [4](#4-renaming-a-parameter-in-a-template) |
| "Replace an image everywhere" | [5](#5-replacing-an-image-everywhere) |
| "Find articles without a certain template" | [6](#6-finding-articles-in-a-category-without-a-certain-template) |
| "Repair dead links in a category" | [8](#8-repairing-dead-links-in-a-category) |
| "A website is gone" | [19](#19-a-website-that-is-gone) |
| "Repair broken archive links" | [20](#20-repairing-broken-archive-links) |
| "Resolve links to a disambiguation page" | [7](#7-resolving-links-to-a-disambiguation-page) |

## All recipes

1. [Correcting a spelling mistake on all pages](#1-correcting-a-spelling-mistake-on-all-pages)
2. [Renaming a category](#2-renaming-a-category)
3. [Adding a category with a sort key](#3-adding-a-category-with-a-sort-key)
4. [Renaming a parameter in a template](#4-renaming-a-parameter-in-a-template)
5. [Replacing an image everywhere](#5-replacing-an-image-everywhere)
6. [Finding articles in a category without a certain template](#6-finding-articles-in-a-category-without-a-certain-template)
7. [Resolving links to a disambiguation page](#7-resolving-links-to-a-disambiguation-page)
8. [Repairing dead links in a category](#8-repairing-dead-links-in-a-category)
9. [Working through a list on a wiki page](#9-working-through-a-list-on-a-wiki-page)
10. [Completing an infobox from Wikidata](#10-completing-an-infobox-from-wikidata)
11. [Making a new article easier to find](#11-making-a-new-article-easier-to-find)
12. [Completing bare footnotes](#12-completing-bare-footnotes)
13. [Fighting vandalism for fifteen minutes](#13-fighting-vandalism-for-fifteen-minutes)
14. [Undoing a whole task](#14-undoing-a-whole-task)
15. [Creating a series of pages](#15-creating-a-series-of-pages)
16. [Running a long job overnight](#16-running-a-long-job-overnight)
17. [Moving to another computer](#17-moving-to-another-computer)
18. [Replacing a web address everywhere](#18-replacing-a-web-address-everywhere)
19. [A website that is gone](#19-a-website-that-is-gone)
20. [Repairing broken archive links](#20-repairing-broken-archive-links)

## 1. Correcting a spelling mistake on all pages

**With one click:** "Correct a spelling mistake" under ["Ready-made tasks"](#ready-made-tasks). It only changes whole words, and also corrects the word with a capital at the start of a sentence. Or by hand:

In the example, "definately" should be "definitely".

1. Choose "Tasks", "New task" and "Empty task".
2. Source: "Search", with `insource:"definately"`. Click "Get".
3. Click "Choose edits" and add a rule: find `\bdefinately\b`, replace with `definitely`, with "Regex" on.
4. Under "Skip pages", tick "Skip if find and replace changed nothing". Click "Save".
5. Go to "3. Review", click "Calculate proposals" and approve or reject each proposal.

Quotations and templates are left alone automatically. Watch out for names and titles.

Are you already in the editor, and did you find the mistake there? Click "On other pages too" in the search bar. The rule and the search are then ready for you.

## 2. Renaming a category

**With one click:** "Rename a category" under ["Ready-made tasks"](#ready-made-tasks). It includes the subcategories. Or by hand:

1. Source: "Category", with the old name. If you also want to change subcategories themselves, tick the "Categories" namespace too.
2. Under "Categories and fixed text", in the field for replacing, enter: `Bridges at London > Bridges in London`.
3. Save, calculate and review. Sort keys are kept.
4. The category page itself has to be renamed separately: open it with "Edit a single page" and use "Move, delete or protect".

## 3. Adding a category with a sort key

1. Make the list, for example by pasting titles.
2. In "Add, one per line", enter: `British writer|%%key%%`.
3. For "Albert Einstein", `%%key%%` becomes "Einstein, Albert". Check names with a particle, such as "van" or "de".

## 4. Renaming a parameter in a template

**With one click:** "Rename a template parameter" under ["Ready-made tasks"](#ready-made-tasks). Or by hand:

1. Source: "Pages with a template", with the name of the template.
2. Under "Templates and files", click "Add template action" and choose "Rename parameter".
3. Enter the template, the old parameter and the new name.
4. If readers will not see the change, first discuss whether such edits are wanted.

If the new name already exists in the template, the app leaves that page alone, so that no data is lost.

## 5. Replacing an image everywhere

**With one click:** "Replace an image everywhere" under ["Ready-made tasks"](#ready-made-tasks). Or by hand:

1. Source: "Pages with a file", with the name of the old file.
2. Under "Templates and files", in the field for files, write: `Old.jpg > New.jpg`.
3. When reviewing, look at the "Preview" too. Is the caption still right?

## 6. Finding articles in a category without a certain template

**With one click:** "Find articles without a certain template" under ["Ready-made tasks"](#ready-made-tasks). It asks the search engine of the wiki, which can also look in the subcategories. Or by hand:

1. Source: "Category", for example `Bridges in London`. Click "Get".
2. Then choose the source "Pages with a template", with `Infobox bridge`.
3. Set "What to do with the results?" to "Remove from the list", and "At most" high enough for all pages with that template.
4. Click "Get". The pages that are left do not have the template.

"Export list" saves the result as wikilinks in a file.

## 7. Resolving links to a disambiguation page

**With one click:** "Resolve links to a disambiguation page" under ["Ready-made tasks"](#ready-made-tasks). Or by hand:

1. Source: "Links to a page", with the title of the disambiguation page.
2. Under "Disambiguation pages", tick "Resolve links to disambiguation pages".
3. Enter the title in "Only these disambiguation pages, one per line" as well.
4. When reviewing, choose the right page for each link. A link that you leave alone does not change.

## 8. Repairing dead links in a category

**With one click:** "Repair dead links in a category" under ["Ready-made tasks"](#ready-made-tasks). With "Also the subcategories" it goes two levels deep. Or by hand:

1. Choose "Link maintenance".
2. Under "How do you want to choose?", choose "From a category and its subcategories", enter the name and click "Suggest pages".
3. Click "Find dead links".
4. When reviewing, open the archive link. If it shows the right page, approve the proposal.

## 9. Working through a list on a wiki page

1. Source: "Problem list (wiki page)", with the title of the page. Click "Get list".
2. In step 2, choose rules or give the AI an instruction, such as "Solve the problem mentioned if you can do so with certainty".
3. When reviewing, you see the problem at the top.
4. When you have finished, go back to step 1 and click "Strike through" or "Remove from the list". You approve that proposal yourself too.

## 10. Completing an infobox from Wikidata

1. Make a list of articles with the infobox.
2. Add a template action: "Fill in parameter if empty". Template `Infobox person`, parameter `birth_date`, value `%%wikidata:P569%%`.
3. Look up the name of the parameter in the documentation of the template.
4. Check every proposal, and preferably also the source on Wikidata. If Wikidata has no value, the action is dropped for that page.

## 11. Making a new article easier to find

1. Open the article with "Edit a single page" and click "Link from other articles". In the task, click "Get", calculate and review.
2. Choose "Wikidata", paste the title, click "Check on Wikidata" and link the article.
3. Use "Check text" to see whether the article has a category.

## 12. Completing bare footnotes

1. Open the article with "Edit a single page".
2. Click "Footnote". If it says how many footnotes have only an address, click "Complete these".
3. Look at the "Difference" and check the title, date and author.
4. Dead addresses stay as they are. Try "Repair dead links" for those.

## 13. Fighting vandalism for fifteen minutes

1. Choose "Fighting vandalism" and tick "Follow live".
2. Press J to go through the list. Press T to revert, or O if the edit is fine.
3. If in doubt, look at the talk page and the other edits by that user.
4. If the edit was well meant, send a short message after reverting.

## 14. Undoing a whole task

1. Open the task and go to "3. Review".
2. Under "Show", tick "Published".
3. Click "Revert everything" below the list, type the number of pages and confirm.
4. Pages that somebody else has edited since may fail. They stay under "Published"; do those by hand.

## 15. Creating a series of pages

1. Paste the titles, or use the source "Red links on a page".
2. Under "Skip pages", set "Pages that do not exist" to "Only create pages, skip existing ones".
3. Write the content in "Text at the start". Code words such as `%%title%%` and `%%quarry:column%%` fill in something different for each page.
4. Review every page. Ask for permission first if you want to create many.

## 16. Running a long job overnight

1. First review a few dozen proposals yourself. Check under "Insight" whether they were all "Right at once".
2. Set the number of pages you want to save, 1000 at most.
3. Click "Save automatically" and confirm.
4. Under "When this is finished", choose "Shut down the computer", and keep the tab open.
5. In the morning, look at "To review" (pages with a warning) and the log.

On most wikis you may only do this with an approved bot account.

## 17. Moving to another computer

1. On the old computer, go to "Settings" and click "Save a backup elsewhere" under "Storage".
2. Install WikiManitas on the new computer and go through the welcome screens.
3. There, click "Use a backup from a file" in the same place, choose the file and click "Put this backup back". Your [preferences](safety-and-privacy.md#preferences-in-a-file) come along too.
4. Log in again and choose which AI you use. Passwords and keys are not in the file.
5. Switch programs and modules in your tasks, extensions and schedules back on yourself, and tick "My bot is approved here" for your other wikis. They are switched off as a precaution.

## 18. Replacing a web address everywhere

A site moved, and many articles still link to the old address. You don't need AI or regular expressions for this.

1. Go to "Tasks", click "New task" and choose "Replace a web address", or find it with Ctrl+P.
2. Enter the full old and new address, for example `http://www.example.org/news/main.html` and `https://news.example.com/en`.
3. Choose what counts as the old address:
   - "Also with http or https, with or without www. and with or without a slash at the end" is on. The app then looks for all those forms, and replaces them all.
   - "Also longer addresses that start with this" is off, so `main.html?page=2` stays as it is. Tick it when a whole site moved: `http://old.example/a/b` then becomes `https://new.example/a/b`.
4. Click "Find pages and make the task". The app collects the articles with that address and says how many there are. The task opens with the list.
5. Click "Start task" and review the proposals. Nothing is published by itself.

Links to a web archive stay as they are, also when they contain the old address. Look at the old address in your browser first: does the new page support the same statements? If the old page is gone, an archived version is often better: see [Repairing dead links in a category](#8-repairing-dead-links-in-a-category).

It is an ordinary task. In step 2 you can see and change the rule and the edit summary, and in step 1 you can add pages outside the articles. A template that builds the address itself, or an address without `http://` or `https://`, is not changed: such pages go to "Skipped".

## 19. A website that is gone

A website stopped, is for sale, or has another owner. Often something still responds there, so a check for dead links sees nothing wrong.

1. Go to "Tasks", click "New task" and choose "A website is gone".
2. Enter the website, such as `example.org`. Parts of it such as `news.example.org` count too.
3. Do you know until when the site was good? Enter that year. The app then never takes an archived version from a later year, which could show the new owner.
4. Click "Find pages and make the task", then "Start task", and review the proposals.

The app does not visit the website itself. It asks the Wayback Machine for the version from the day of the visit if the source gives that, and otherwise for the last one from the year you entered. Without a year and without a day of the visit, each proposal has a note: open the archived version and look whether it shows the source.

Links that have an archived version already are not in the list. To keep an eye on new links, click "Schedule" in step 3 of the task: see [Tasks that start by themselves](scheduled-tasks.md).

## 20. Repairing broken archive links

Some links to the Wayback Machine went wrong when somebody added them. "Repair broken archive links" under ["Ready-made tasks"](#ready-made-tasks) looks for them in all articles. There is nothing to fill in.

| What is wrong | What the app does |
|---|---|
| an archived version of an archived version: `web.archive.org/web/2013…/https://web.archive.org/web/2012…/http://example.org` | keeps the inner one. If the days differ, a note asks you to check the archive date |
| a space: `web.archive.org/web/2016…/ http://example.org` | removes the space |
| no address: `web.archive.org/web/2012…/` | takes the address from the same citation template. If it is not there, nothing changes and a note names the link |

The search of a large wiki stops after a while and then gives only a part of the pages. Finished? Click "Get" in step 1 again, which often gives more, or take the pages from a [query on Quarry](scheduled-tasks.md#quarry-petscan-and-pagepile), which has no such limit. You can also tick this correction in any other task, under "Standard corrections".

To do this again and again, click "Schedule" at the top of the task.
