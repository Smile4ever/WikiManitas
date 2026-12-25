# Translating

**What is it for?** Turning an article from one Wikipedia into an article for another, section by section, with the required attribution. You translate into the language of the wiki of the tab, from any other language. It works the same for Wikivoyage, Wikibooks, Wikinews, Wikiquote, Wikisource, Wikiversity and Wiktionary, from another language of the same project.

## Step by step

1. Choose "New article", type the title and click "Translate". Or click the translate button next to a subject. For a translation without an article, use "Separate translations".
2. Give the address of the source article, or its title and language. The list has the largest Wikipedias. For any other, choose "Another language" and type its code, such as `cy`.
3. The app fetches the source and converts what it can without AI: links to articles on your wiki, categories, images, the list of footnotes, dates in sources, and citation templates such as `cite web`. What your wiki does not have is listed under "Not carried over".
4. Translate each section with either:
   - "Copy the source and translate it myself", or
   - "AI draft". Footnotes and templates do not go through the AI, so they cannot get damaged.
5. Compare each section with the source and tick "Checked against the source". If you change anything after that, the tick disappears.
6. Put the sections into your article with "Put checked sections into the article", or publish the separate translation.

## Warnings

Below a section the app reports:

- numbers from the source that are missing, and numbers that are not in the source
- a different number of footnotes
- links that the AI made up; these have been removed

A warning does not always mean a mistake. "Twaalf" (twelve) instead of "12" also counts as a difference.

## Publishing

- **As an article:** only when every section has been checked.
- **In your sandbox:** at any time. Categories are switched off there, so that your sandbox does not appear among the articles.

The attribution is added for you. It is required: the authors of the original must be credited. How depends on the wiki:

| Wiki | Attribution |
|---|---|
| Dutch | `{{Bronvermelding anderstalige Wikipedia}}` in the article, and the summary. If you used an AI draft, the summary says so |
| French, Portuguese | `{{Traduction/Référence}}` or `{{Tradução/ref}}` in the article, and the summary |
| English | the summary, and `{{Translated page}}` on the talk page. The app shows that template after publishing; you put it there yourself |
| German | the summary. This wiki wants the history of the source imported first: see below |
| Others | the summary, with a link to the source and its version |

If you change the summary, leave the link to the source in it.

## The history of the source on the German Wikipedia

An administrator puts the history of the source on a page under your user page. Your translation goes on top of it, and that page becomes the article.

1. Click "Ask for the import" at the top of the translation. The app places the request on `Wikipedia:Importwünsche` with your account, in the form that page asks for.
2. Translate in the app. An administrator does the import; the app cannot do that for you.
3. Click "Check whether it is there". Once it is, the app publishes your sandbox on that page.
4. Publish as an article. The app moves the page, so the article has the whole history. Your account needs the right to move pages.

If you already published the article without the history, the same button asks for an import afterwards. For sections that you put into an article of your own, ask for the import yourself.

## Tips

- Check the sources too. Otherwise a mistake in the original becomes a mistake on your wiki.
- If your wiki already has an article on the subject, the app tells you. It is better to expand that one.
- Read the rules of your wiki about AI text if you use an AI draft. On the Dutch Wikipedia that is `Wikipedia:AI en Wikipedia`.
- Citation templates are known for fourteen large Wikipedias. On others the app asks the wiki which ones it has. If that gives nothing, sources become plain text.

## What can go wrong?

- **"This is a redirect. Give the article itself."** Use the title it leads to.
- **"Choose another language than that of this wiki, for example en, de or fr."** The address belongs to an article on the wiki you write for.
- **"You can only translate articles for a Wikipedia."** The tab is on another kind of wiki, such as Commons. Choose a Wikipedia for the tab.
- **Footnotes are at the bottom of a section.** The AI left them out and the app kept them. Put them in the right place yourself.
