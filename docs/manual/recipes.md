# Recipes

How do I...? Common tasks from start to finish. Use test mode the first time.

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

## 1. Correcting a spelling mistake on all pages

In the example, "definately" should be "definitely".

1. Choose "Bot edits" and "New task".
2. Source: "Search", with `insource:"definately"`. Click "Get".
3. Click "Choose edits" and add a rule: find `\bdefinately\b`, replace with `definitely`, with "Regex" on.
4. Under "Skip pages", tick "Skip if find and replace changed nothing". Click "Save".
5. Go to "3. Review", click "Calculate proposals" and approve or reject each proposal.

Quotations and templates are left alone automatically. Watch out for names and titles.

Are you already in the editor, and did you find the mistake there? Click "On other pages too" in the search bar. The rule and the search are then ready for you.

## 2. Renaming a category

1. Source: "Category", with the old name. If you also want to change subcategories themselves, tick the "Categories" namespace too.
2. Under "Categories and fixed text", in the field for replacing, enter: `Bridges at London > Bridges in London`.
3. Save, calculate and review. Sort keys are kept.
4. The category page itself has to be renamed separately: open it with "Edit a single page" and use "Move, delete or protect".

## 3. Adding a category with a sort key

1. Make the list, for example by pasting titles.
2. In "Add, one per line", enter: `British writer|%%key%%`.
3. For "Albert Einstein", `%%key%%` becomes "Einstein, Albert". Check names with a particle, such as "van" or "de".

## 4. Renaming a parameter in a template

1. Source: "Pages with a template", with the name of the template.
2. Under "Templates and files", click "Add template action" and choose "Rename parameter".
3. Enter the template, the old parameter and the new name.
4. If readers will not see the change, first discuss whether such edits are wanted.

If the new name already exists in the template, the app leaves that page alone, so that no data is lost.

## 5. Replacing an image everywhere

1. Source: "Pages with a file", with the name of the old file.
2. Under "Templates and files", in the field for files, write: `Old.jpg > New.jpg`.
3. When reviewing, look at the "Preview" too. Is the caption still right?

## 6. Finding articles in a category without a certain template

1. Source: "Category", for example `Bridges in London`. Click "Get".
2. Then choose the source "Pages with a template", with `Infobox bridge`.
3. Set "What to do with the results?" to "Remove from the list", and "At most" high enough for all pages with that template.
4. Click "Get". The pages that are left do not have the template.

"Export list" saves the result as wikilinks in a file.

## 7. Resolving links to a disambiguation page

1. Source: "Links to a page", with the title of the disambiguation page.
2. Under "Disambiguation pages", tick "Resolve links to disambiguation pages".
3. Enter the title in "Only these disambiguation pages, one per line" as well.
4. When reviewing, choose the right page for each link. A link that you leave alone does not change.

## 8. Repairing dead links in a category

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
3. There, click "Use a backup from a file" in the same place, choose the file and click "Put this backup back".
4. Log in again and set your preferences. Those are not included, and neither are passwords and keys.
5. Switch programs and modules in your tasks back on yourself. They are switched off as a precaution.
