# New article

**What is it for?** From idea to published article: finding a subject, collecting sources, writing, and publishing in your sandbox or as an article. It works on every wiki: the article is for the wiki of the tab. The outline, the headings, the footnotes and the text of the AI follow the language and the habits of that wiki.

- [Looking for a subject?](#looking-for-a-subject)
- [Getting started](#getting-started)
- [Sources](#sources)
- [Writing](#writing)
- [The AI chat](#the-ai-chat)
- [Publishing](#publishing)
- [Afterwards](#afterwards)

> Many Wikipedias restrict AI text, and some forbid it. The Dutch Wikipedia has no consensus on it: an article written with it may be deleted. Read the rules of your wiki before you begin (on the Dutch Wikipedia `Wikipedia:AI en Wikipedia`). You are responsible for what you publish.

## Looking for a subject?

Choose a way to search and click "Show subjects":

- **"On a wish list"**: give a page with wanted articles, such as your own list (`User:Name/wishlist`, a page under your user page) or a page with requested articles, such as those under `Wikipedia:Requested articles` on the English Wikipedia. For ten large Wikipedias the app suggests such pages; on others you type the title yourself. An ordinary article works too. You see which links have no article yet, under which heading they are, and in which other languages the article exists. Watch the capitals: `/wishlist` and `/Wishlist` are different pages.
- **"In another language"**: search for a subject in another Wikipedia. You only see articles that do not exist on your wiki, with those in the most languages first. Choose one of the largest Wikipedias, or "Another language" and type its code, such as `cy`.
- **"Most linked"**: the missing articles that most pages link to. Wikipedia refreshes this list a few times a month. The app leaves out what has been written in the meantime. Many of these links come from navigation boxes.

Click a subject to start an article, or use the button to translate it from another language.

## Getting started

Type the title under "What is it about?" and choose:

- "Start with AI chat"
- "Write it myself"
- "Translate": see [Translating](translating.md)

You are not tied to your choice. Everything comes together in one text, and you can always switch. Under "Your drafts" you find articles you have already started. "Remove" puts one in the [trash](start-screen-and-tabs.md#the-trash) for 30 days.

## Sources

1. Open "Sources" on the right.
2. Paste the address of a source and click "Add". The app reads the page, so that the AI can work with it.
3. Check the title and the "Publisher".
4. Put the cursor in your text and click "Refer to this". A footnote is added.

You can still use a source that cannot be read, such as a PDF with only scanned pages, for a footnote, but the AI does not see what is in it. An article can have at most forty sources. If a source is used as a footnote in the text, you can only remove it once that footnote is gone.

## Writing

- **"Insert outline"** sets up the usual parts of an article.
- Above the text are the tools from [Editing a single page](editing-a-page.md), such as footnotes, templates, images and "Check text".
- **"Preview"** shows the article, "Keep writing" takes you back. The categories are below the text, as on Wikipedia.
- **"Preview beside the text"** puts the article next to your text, if the window is wide enough. It updates when you stop typing for a moment. In a narrower window the tools on the right make room for it.
- **"Tools"** hides the column with AI chat, sources and translation, or shows it again.
- Below the text you see remarks, for example about paragraphs without a footnote or a missing category.
- Ctrl+S saves. Your text is in the app, not on Wikipedia.

## The AI chat

Ask for sources, a first version or a change. There are a few questions to start with.

- If the AI mentions a source, you add it with "Add as source".
- **The AI can also add a source itself**, when it uses a page in the text that it found. The app reads that page first. If that fails, the AI may not cite it. The source is then in the list under "Sources", so check whether it is reliable. If you do not accept the text, the sources that came with it go too.
- If the AI writes text, choose "Accept" or "Do not accept" right in the chat. "View proposal" shows the difference. There you can take out single changes, with ↶ or a click on the change, before you accept the rest.
- The AI always gives the article a category that exists on the wiki.
- The app warns you about numbers that are in none of the sources, and removes footnotes that the AI made up.
- The AI gets the text of your sources. If they are very long together, it gets the beginning of the longest ones and reads the rest itself. It can also read other web pages and PDF files, unless "Searches per sentence" is 0 in Settings. It cannot read pages behind a login or scanned pages.
- The AI sees the complete wikitext and can change all of it. You can ask it to give footnotes a better name, or to fill in the title and authors from the source.

If the article has no category yet, a field for it appears below the text. Enter a name and click "Add". Publishing a new article without a category is possible, but the app asks you to confirm it.

This is how to keep the article reliable: add good sources first, then ask for a first version, and compare every sentence with the source. Rewrite it in your own words.

### Another title

Ask for another title, for example because a name in it has to go. The proposal is in the chat: click "Use this title". That only changes your draft, and you can still type another title yourself.

Did you publish the article already? Then its old title is above the text. "Move to the new title" moves that page, with your account for edits by hand. The old title then leads to the new one, and it stays visible in the history and the log. Only an administrator can hide it there.

## Publishing

1. Under "Publish as", choose where it goes:
   - "Sandbox": a page under your own user page, where you can keep working in peace.
   - "Article": the article itself, with the title at the top.
   - "Other page": any page. Enter the full title under "Page title", with the namespace, such as `User:Example/Coffee` for a page under the user page of somebody else. You can also paste the address of the page.
2. For an article, first tick "Whole text checked against the sources". Anywhere else you can publish without that, and the app turns the categories into ordinary links, because only articles belong in them.
   A redirect, such as `#REDIRECT [[Coffee]]`, needs no tick, no category and no introduction, so the app does not ask for them. If you leave the summary empty, the wiki fills it in.
3. Check the summary and click "Publish". If parts of the article are translated, the summary names the source. Leave that in. If you publish again later, the button is called "Update".

## Afterwards

- "View" opens the published page.
- On the English Wikipedia, the talk page of a translated article also names the source. The app shows the template for that, which you copy to the talk page yourself.
- "Link on Wikidata" links the article to the other languages.
- "Link from other articles" finds articles that already mention the title, and makes a task to link them.

## What can go wrong?

- **"This page already exists."** The app does not overwrite a page that you did not publish from this draft. Choose another title, or edit that page with [Edit a single page](editing-a-page.md).
- **"An article with this title already exists."** Expand that article, or choose another title.
- **"This text is too long for the AI."** Carry on without the AI, or ask for help with a shorter article.
- **"A change did not match exactly and was left out".** The AI did not quote the old text word for word. Ask again.
