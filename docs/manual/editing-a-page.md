# Editing a single page

**What is it for?** An ordinary edit by hand, but with more help than on Wikipedia itself: find and replace, a check of the markup, template help, footnotes from a web address, Wikidata and AI.

- [Step by step](#step-by-step)
- [Draft, difference and preview](#draft-difference-and-preview)
- [Typing and formatting](#typing-and-formatting)
- [Editing one section](#editing-one-section)
- [Tables](#tables)
- [The visual editor](#the-visual-editor)
- [Find and replace](#find-and-replace)
- [Checking the text](#checking-the-text)
- [Cleaning up markup](#cleaning-up-markup)
- [Wikify](#wikify)
- [Repairing dead links](#repairing-dead-links)
- [Footnotes](#footnotes)
- [Does the source say this?](#does-the-source-say-this)
- [What other languages have](#what-other-languages-have)
- [Template help](#template-help)
- [Images](#images)
- [Wikidata in the editor](#wikidata-in-the-editor)
- [Asking the AI](#asking-the-ai)
- [History](#history)
- [Links from other articles](#links-from-other-articles)
- [Somebody else is editing the same page](#somebody-else-is-editing-the-same-page)

## Step by step

1. On the start screen, fill in the page at "Edit a single page". You can give a title or a full address.
2. Edit the text.
3. Check your work with "Difference" and "Preview".
4. Check the "Edit summary".
5. Click "Publish", or press Ctrl+Enter.

If the page does not exist yet, choose "Create new page". For an article the button is "Start new article", which opens [New article](new-article.md). After publishing, "Edit latest version" lets you carry on right away.

If the page is a redirect, the page it leads to opens, as on Wikipedia. "Redirected from" above the text says where you came from, and "Edit the redirect" opens the redirect itself. A redirect with unfinished changes of yours opens right away.

## Draft, difference and preview

**Draft.** Your text is kept when you switch tabs or close the app. Ctrl+S saves it right away, without publishing. That also works for settings, tasks, sentences, articles and translations. "Start over" throws your changes away.

**"Difference"** shows what you changed. Click a single change to undo only that one, or a line number to go to that line.

Where there is room, the old text is on the left and the new text on the right. With long paragraphs it can be easier to have the new line below the old one: click "Side by side" above the difference to turn that off or on. The app remembers it for every difference. In a narrow window or panel the new line is always below the old one.

**"Preview"** shows the page as it will look. On a wide screen, "Preview beside the text" puts the article next to your text. It updates by itself when you stop typing for a moment. Click a link there to open the page in a tab, or Ctrl+click to open it in your browser. Right-click a link for both choices and to copy it.

**The summary** is optional. It compares your text with the page on the wiki, not with versions in between that you did not publish. If you undo or replace something, its description goes too. If you type something yourself, it stays. Empty the field to get a new suggestion at your next step. If you change something in one section only, you can tick "Name the section". The summary then starts with the name of that section, as on Wikipedia itself.

## Typing and formatting

- **Bold, italic, link:** Ctrl+B, Ctrl+I and Ctrl+K, or the buttons above the text. Select some text first.
- **Suggestions:** type `[[` or `{{` and at least two letters. The app suggests existing pages or templates. On the Dutch Wikipedia it suggests categories after `[[Categorie:`. Choose with the arrow keys and Enter or Tab; the brackets are closed for you. Esc closes the list.
- **"Special characters"** (Ω): characters that are not on your keyboard, your signature, lists, and markup such as strikethrough. You can store text you use often there with "Keep the selected text here".
- **"Go to section"** appears when the text has at least three headings.
- **Colours:** templates, links, footnotes, headings and comments each have their own colour. You can turn this off in "Settings", under "General". Above 300,000 characters there are no colours, so that typing stays smooth.
- **Undo:** Ctrl+Z, also after using one of the tools.

## Editing one section

Choose a section under "Edit one section". The text field then shows only that section, with its subsections. "Introduction" is everything above the first heading. Choose another section in the same list, or click "Show the whole page" to go back.

- Only the view is smaller. The draft, "Difference", "Preview", "Check text" and publishing work with the whole page, so a footnote that is defined in another section is not reported as a mistake.
- The edit summary starts with the name of the section. You can switch that off with "Name the section".
- "Find and replace", "Clean up markup", "Repair dead links" and "Wikify" only look at the section. If cleaning up would change footnotes that other sections use too, nothing is applied and you get a message.
- If a tool changes something outside the section, such as a list of footnotes at the end of the page, you see the whole page again, with a note.
- Ctrl+Z goes back to the moment you opened the section, not further. In "Difference" you can undo every change.

## Tables

Put the cursor in a table and click "Table". The table opens as a grid. If the cursor is not in a table, you get a new one, which goes below the line of the cursor.

1. Click a cell and type. You write wikitext, so links, templates and footnotes work as usual. Enter goes to the next row, Tab to the next cell, and Shift+Enter starts a new line.
2. With the buttons for "Row" and "Column" you insert, move and delete the row or column of that cell, or make it a header. You can also add a caption, and let readers sort the table.
3. Click "Put in the text". Ctrl+Z takes the whole change back at once. "Undo" in the grid takes back one step.

**From a spreadsheet:** copy the cells there and paste them in a cell of the grid. They fill the cells to the right and below, and the table grows if needed. In a new, empty table the first row becomes the header.

- What you did not change stays exactly as it was: styles, merged cells, comments, and the way the rows are written. A `|` that you type in a cell becomes `&#124;`, because otherwise it would start a new cell.
- The app refuses a table that it cannot edit safely: one with another table in it, one of which templates make the rows or cells, or one with mistakes in the markup. Edit it in the text or in the visual editor. For a table in a table, put the cursor in the inner one.
- Sometimes merged cells are in the way of moving a row or column. Then nothing happens and you get a message.
- The grid stays open while you look at the difference, but it is not part of your draft. Put it in the text before you close the tab or the app. You cannot publish while it has changes that are not in the text.

## The visual editor

Would you rather edit the page as it looks, for example a table? Click "Visual editor". The visual editor of the wiki itself opens in a separate window, with your text in it, including what you did not publish yet.

1. Make your changes there.
2. Click "Back to WikiManitas", where "Publish changes" normally is.
3. Your text now has those changes. Check "Difference" and publish as usual.

- Nothing is published from that window. You don't have to log in there.
- Close the window without going back, and your changes there are gone. The editor asks first. Do go back before you close the app itself.
- You can keep working in the app in the meantime. What you change there is put together with what you did in the visual editor. If you changed the same place twice, you choose which text to keep.
- Ctrl+Z takes back what came from the visual editor.
- Wikis decide for which pages they offer it. On Wikipedia that is not the case for talk pages and templates, for example.
- One page at a time can be open in it. It is not there on Android.

## Find and replace

Press Ctrl+F. If you selected text, it is already filled in.

- "Next" or Enter goes to the next match, Shift+Enter to the previous one.
- "Replace" changes one match, "Replace all" changes them all.
- Capitals make no difference, unless you tick "Case sensitive".
- With "Regex" you search with a pattern, and use `$1` for a group. The differences from a task are explained in [Find and replace](find-and-replace.md).
- Esc closes the bar.

### The same mistake on other pages

Click "On other pages too". The app makes a task with that rule and fills in a search. Get the pages and approve each edit yourself.

## Checking the text

While you type, the app checks the markup. If it finds mistakes, the "Check text" button shows how many. Click it to see them; "Show" takes you to the right place.

- **"Mistakes in the markup"**: brackets and footnotes that are not closed, bold or italic text without an end, headings that are not right, an ISBN with a wrong check digit, a template with the same parameter twice, a footnote name that does not exist.
- **"Worth a look"** (for articles): a footnote that is only an address, a link in a heading, a date that can be read in two ways, no category, no introduction.
- **"Does not exist"**: categories, files and templates that are not there.
- **"Links to disambiguation pages"**: choose the page that is meant from the list, or remove the link.
- **Red links, and pages that are linked more than once.** These are not always wrong, so the lists are folded.

At the top you also see the number of words, links, footnotes, images and categories. The app changes nothing here by itself. The check also works on other wikis and while you review bot edits.

## Cleaning up markup

"Clean up markup" applies most of the standard corrections in one go. A few are left out, because not every wiki wants them; [Choosing edits](choosing-edits.md) shows which ones. Check the difference afterwards.

It also turns an external link in a sentence, such as `a [https://example.org conversation] with`, into a footnote with the title and other details of that page. Lists of links and chapters such as "External links" stay as they are.

In an infobox or another template with one parameter per line, `=` signs that are lined up stay lined up. If the whole column stands too far to the right, it moves to just behind the longest name. The standard correction for bot edits leaves such a column where it is.

An introduction that stands right behind the `}}` of an infobox gets a line of its own.

## Wikify

"Wikify" has the AI propose links to other pages, and turn plain text, HTML or Markdown into wiki markup. If you select a part of the text first, it only looks at that part. The words themselves stay the same. Only on the Dutch Wikipedia, months lose a capital that they should not have: "24 Februari 2014" becomes "24 februari 2014".

"Wikify" only runs when you click it. What it would work on, the app does look up for every article that you open, without AI. If it finds something, it is beside the text under "Points to improve":

- **Hardly any links** to other pages, or **HTML or Markdown** instead of wiki markup. "Wikify" with that point asks the AI for proposals.
- On the Dutch Wikipedia, **names of months with a capital**, such as "17 April 2010", also in an infobox. "Write in lower case" corrects all of them at once, without AI. Titles, names, quotes and the beginning of a sentence keep their capital.

The proposals of the AI appear in "Ask AI", one per sentence or heading; you choose which ones to apply. The app looks up every page that the AI links to. If a page does not exist or is a disambiguation page, you see a warning with that edit.

## Repairing dead links

"Repair dead links" checks the sources in the text and adds an archive link where one is needed. You get a message about links that you have to look at yourself. The rules are in [Choosing edits](choosing-edits.md).

## Footnotes

1. Put the cursor where the footnote should go.
2. Click "Footnote", or press Ctrl+Shift+K.
3. Paste the web address of the source, or a DOI, ISBN or PMID.
4. Click "Insert footnote".

The app looks up the title, author and date and fills in the template your wiki uses, such as `{{Cite web}}` or `{{Cite book}}` on the English Wikipedia. **Always check the details:** not every site supplies them correctly.

- If the source is already in the text, you get a short reference to that footnote. If the footnote has no name yet, the app gives it one.
- If the page cannot be read, the app asks you for the title.
- If the text has footnotes that are only an address, you see how many. "Complete these" completes them all in one go. What cannot be read stays as it is.

### The same footnote more than once

If the article has footnotes with exactly the same content, "Footnote" says how many. Click "Merge identical footnotes" to see the difference, and "Apply" if you agree. The first one then gets a name and the others become a short reference to it, such as `<ref name="bbc" />`.

- An existing name is used again. Otherwise the app takes the name of the site, or the author and the year, such as `Smith2001`. Names such as `:0` make way for a readable one, if there is one.
- Footnotes that differ in anything, such as the page number or the day you looked at the source, stay apart. Only spaces and line breaks don't count.
- Footnotes in different groups stay apart. So do short ones such as "Smith, p. 4", and "ibid.", because what they refer to depends on their place.
- If all copies are in infoboxes or other templates, they stay as they are: the app cannot know whether the template shows them.
- One name with two different footnotes is a mistake that you have to solve yourself; "Check text" shows it.

**Some wikis don't want you to change the style of citing in an article** without agreement, or only for this. Look at the customs of your wiki first. The same correction can be part of a [task](choosing-edits.md#standard-corrections), where it is off until you choose it, and it is also in "Clean up markup".

The details of a new footnote come from Citoid, the Wikimedia service that the visual editor uses too.

## Does the source say this?

Put the cursor in a sentence with a footnote and click "Check source". You see the sentence, with the text of its source below it, at the place that looks most like the sentence. The words they share are marked. If you move the cursor to another sentence, the panel follows.

- **"Numbers that are not in the source"** is a good place to start: a year or an amount may have been changed later.
- More than one footnote behind the sentence? Click the one you want to read.
- If the page is gone, you see the archived copy from the footnote or the Wayback Machine, and the app says so.
- A book, a page behind a login or a scan cannot be read. The app then says why.
- If the source is in another language, few or no words match. Look for names and numbers yourself.

### Text that looks copied

If a sentence is nearly the same as its source, the app says "This sentence looks like the text of the source" and shows both passages next to each other. It does this without AI, with the text it reads anyway. It only looks at long rows of the same words; quotations, names, titles and lists don't count.

**It is a reason to look, not proof.** The source may have a free licence, or may have copied Wikipedia. If neither is the case, write it in your own words. No message does not mean that nothing was copied either: a translation, for example, is not found.

### What it does not do

The app changes nothing in your text, and does not say whether a sentence is *true*: only what its source says.

### The verdict of the AI

Click "Have the AI judge it". The AI only gets the sentence and the text of the source, and cannot search anywhere else.

| Verdict | Means |
|---|---|
| "The source says this" | with the passage that says it |
| "The source says only a part of this" | with what is missing |
| "Not found in the source" | the source says nothing of the kind, or something else |
| "Could not be checked" | with the reason, such as a page that does not load |

The app checks the AI too. If the passage is not literally in the source, or a number of the sentence is not in the passage, the verdict becomes more careful. So it is often too strict: "only a part" can be about a detail. It can also be wrong, so read the passage yourself before you change something.

For the whole article, use "Check the sources" above the points to improve. See [Assessing articles](assessing-articles.md#checking-the-sources).

## What other languages have

Click "Other languages" to see in which languages the article exists, with its length and the number of sentences with a source. Tick at most four languages and click "Compare". This works without AI and without translating anything.

- **"Subjects your article does not mention"**: pages on your own wiki that the other articles link to in a sentence, and yours does not. What several languages mention comes first. Click a title to open that page.
- **"Sources your article does not have"**: click "Make a footnote" to put one at the cursor in your text. Read the source first.

- **"Facts with AI"**: the AI compares both articles and names facts that yours lacks, or that differ. With each one you see the sentence in the other article and whether its source says it. If the source does not say it, do not take it over. If the two articles differ, you see both; the app does not say who is right.

With each line you see the sentence in the other language. Not everything on the list belongs in your article: you decide.

**Write it in your own words**, with the source. If you do translate a sentence, the licence of Wikipedia asks you to name the article it comes from in the edit summary. [Translating](translating.md) does that for you.

## Template help

Click "Template". If the cursor is in a template, you update that one. Otherwise, type a name and click "Show parameters".

- You see explanations, required fields and lists of choices, if the template has them (in TemplateData). If it has no documentation, the app reads the names from the code.
- At first you only see the important parameters; a button shows them all.
- "Suggestions from Wikidata" gives values for fields it recognises. Click a suggestion to use it.
- Click "Insert template" or "Update template".

## Images

1. Click "Image". The search on Wikimedia Commons starts with the title of the article.
2. Choose an image. You see the year, author and licence.
3. Type a "Caption" and click "Insert at the cursor".

For an infobox, choose "Only the file name". "View on Commons" opens the full description.

## Wikidata in the editor

The "Wikidata" button shows what is known about the subject, with date and source. Click a value to insert it, or "With footnote" to include the source. You can also compare with the infobox and add statements. See [Wikidata](wikidata.md#comparing-with-the-infobox).

## Asking the AI

Ask a question or give an instruction in the conversation beside your text. It is open right away when you open a page, if the window is wide enough; "Ask AI" closes and opens it. If you close it, it also stays closed on the next pages that you open, until you open it again. The AI also knows the points to improve beside the text: ask what is left, or have it work on them. A point is ticked when you apply the edit for it, and if you ask, the AI ticks, opens or adds points itself. The conversation is to the right of your text; in a narrow window it is above the text. Drag its edge to make it wider or narrower; the app remembers that. Double-click the edge for the normal width. Enter sends it, Shift+Enter starts a new line. You can refer to earlier questions, answers and edits. Above the field are some common questions, such as "What is missing from this article?"; one click asks them right away.

### Fact check and update

Above the field is a row "Fact check and update" with ready-made instructions. One click starts one:

| Button | What the AI does |
|---|---|
| "Fact check this article." | looks up on the web whether the claims that matter most are true |
| "Fact check the selected text." | the same for what you selected, claim by claim. Select a sentence or paragraph first |
| "Check names, dates and numbers." | only those, also in the infobox and tables, and whether they fit together |
| "Check what is said about living people." | begins with what can harm somebody. It proposes to remove a harmful claim without a footnote if it finds no reliable source |
| "Check the quotations at their source." | compares the words with the source, and looks who said them |
| "Which sentences are outdated? Update them with a source." | looks up what has changed since, and proposes each newer fact with its date and source. To find outdated sentences in many articles at once, use [Outdated sentences](outdated-sentences.md) |
| "Look for contradictions in the article." | compares the introduction, infobox, tables and text with each other and with Wikidata, without searching the web |
| "Check whether the sources support the text." | only looks at the sources that are in the article. For one sentence, "Check source" shows both next to each other |

How reliable this is depends on the model. Use one of the most capable ones for the best result: see [Choosing a model](using-ai.md#choosing-a-model).

You read what is wrong, what it could not confirm and what it did not check, with links. If a source clearly contradicts the article, it proposes an edit with that source as a footnote. It does not check every sentence and can be wrong, so open the source before you apply an edit. If "Searches per sentence" in "Settings" is 0, only "Look for contradictions in the article." is there.

[AI chat](using-ai.md#ai-chat) has fact checks for an article or a claim, can look for what is outdated in an article, and "Ask AI" in [Fighting vandalism](fighting-vandalism.md) has one for the change you are looking at.

### What you do with the answer

The AI never changes your text by itself. You see each edit separately, with the reason:

- "Apply" or "Do not apply", or all of them at once
- "Show" takes you to the place in the text
- Ctrl+Z turns an applied edit back into a proposal

Sometimes the AI writes new text in its answer, for example several versions to choose from. Then there is an "Apply" button below each text. First click in your text where it should go, or select what it should replace.

If your text gets its first footnote, the app also adds the list of footnotes, the way your wiki does it: `{{Appendix}}` on the Dutch Wikipedia, for example, and `{{Reflist}}` under "References" on the English one. If the page has an `{{Appendix}}` without a list in it, `{{References}}` is added there. It does not do that on talk pages, or on wikis whose customs it does not know.

**Addresses.** The app looks up every new address that the AI gives. An edit with an address that has no page is not used, and you get a warning if there is such an address in an answer or a message. Still open a source yourself: the page can exist and say something else.

The summary only mentions what you applied. You can also ask for another one, such as "Make the edit summary shorter". The AI puts it in the field right away, also when it has no edits for the text. If you changed the summary yourself in the meantime, yours stays.

**Archive links.** If you ask for an archive link, the AI looks for a copy in the Wayback Machine. If there is none, it can have the page saved there. That can take a few minutes. You don't need an account for it: see [Using AI](using-ai.md#archive-links). A new copy like this is public, also in test mode.

**Earlier edits.** You can also ask about what others changed, for example "Did the last user remove something we should have kept?". The AI gets the last 15 versions: who edited, when, and which lines went and came. With very large edits it does not see everything, and it then says so.

**Another title.** The AI can also propose another title for the page. You can change it first. "Move" moves the page after you confirm, and what you were writing goes along. A page that is not on the wiki yet only gets another title in the app.

**Other pages.** The AI can also read the talk page, other articles and guidelines, and propose a message or another page to edit. See [AI chat](using-ai.md#ai-chat).

The conversation and its proposals are kept, also when you close the app, until you click "New conversation". The old one then stays in the trash for 30 days. See [Using AI](using-ai.md#ai-chat).

## History

"History" (H) shows the versions of the page, newest first. Click an edit to see what it changed, or choose "Compared with your text".

- **"Undo this edit"** takes only that one edit out of your text, even if others came after it. If the same lines were changed again later, the app tells you that it cannot be done.
- **"Restore this version"** puts the complete old text in the editor.

In both cases the app fills in the summary and shows you the difference first. You publish it yourself.

## Links from other articles

Often nothing links to a new article yet. Click "Link from other articles" at the top. The app makes a task that finds articles that mention the title without a link, and that links the first mention. Headings, templates and existing links are left alone. Click "Get", have the proposals calculated and approve them one by one.

At the top you also find "Talk", "Logs", "What links here", "Watch" and "Move, delete or protect". "Talk" opens the talk page [as a conversation](talk-pages.md). "Move, delete or protect" is explained in [Tasks](tasks.md#moving-deleting-and-protecting).

## Somebody else is editing the same page

If you publish just after somebody else edited the page, nothing is lost.

- **In different places:** the app puts both edits together in your text. Check it and publish again. The same happens when you reopen an unfinished page later.
- **In the same words:** your text stays, and the difference compares it with the newest version. Take over what you want to keep.

If the page contains `{{in use}}`, you get a warning. Somebody else is working on it.

## What can go wrong?

- **"Publish" is greyed out.** Nothing has changed, or you already saved this text in test mode. The reason is shown next to the buttons.
- **"Not saved", with an explanation.** Wikipedia refused the edit, for example because of page protection or a filter. The explanation comes from Wikipedia. Your text is kept.
- **A warning about brackets or footnotes.** See [Troubleshooting](troubleshooting.md).
