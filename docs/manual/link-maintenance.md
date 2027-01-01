# Link maintenance

**What is it for?** Web pages disappear, and then nobody can check the source any more. Here you find dead links and add an archived version. You can do that yourself, with proposals that you approve, or with InternetArchiveBot (IABot).

- [Choosing pages](#choosing-pages)
- [Checking links yourself](#checking-links-yourself)
- [Using IABot](#using-iabot)
- [Seeing what changed](#seeing-what-changed)

## Choosing pages

Paste titles, one per line. If you don't know which pages to take, pick a way under "How do you want to choose?":

- "Marked with the template …": pages with the template that this wiki uses for dead links. With "Subject (optional)" you only get pages about that subject.
- "In the category …": the same for the category of this wiki. The number of pages is behind it.
- "Websites with many dead links, from the WikiProject": choose a website, with what the project says about it. Only on the Dutch Wikipedia, whose WikiProject Linkonderhoud keeps such a list.
- "Articles with many links, from the WikiProject": also only on the Dutch Wikipedia
- "With links to a website": enter an address, such as `www.example.org/news`. Without a path, you also get its subdomains. Useful when a website has moved or disappeared.
- "Linked from a wiki page, such as a work list": all articles that this page links to
- "Random articles"
- "About a subject"
- "From a category and its subcategories"
- "Pages I edited recently"
- "My watchlist"

You only see the ways that this wiki has. The app looks up its template and category on Wikidata. Below the button are links to the help page, the category and the WikiProject.

Set "How many pages?" (1 to 500, normally 10) and click "Suggest pages". The titles are added to the list. Remove the ones you don't want, or click again for more. You can also take over the waiting pages of a task.

[Assessing articles](assessing-articles.md) and [Wikidata](wikidata.md) have the same help, without the ways for dead links.

## Checking links yourself

1. Click "Find dead links". The app makes a [task](tasks.md), named after the first page and the number of other pages.
2. It checks the links and looks for archived versions in the Wayback Machine.
3. You look at each page and approve or reject it, as with [other tasks](tasks.md).

What the app sees as a dead link, and what it then does, is explained in [Choosing edits](choosing-edits.md). It works on every wiki, with the citation templates of that wiki.

## Using IABot

IABot is a bot run by the Internet Archive. It knows many sites and works on many wikis.

> IABot saves its edits itself, without a proposal first. That is why you cannot use it in test mode. It changes a single page under your own name; more pages go to its queue.

1. Choose pages and click "Open IABot". IABot opens in a tab, with the titles filled in. Above the page you see which site you are on. If you would rather use your own browser, choose "Open in my browser".
2. Log in there with your Wikimedia account and start IABot yourself.
3. With many pages, "Copy titles" can be handy if you want to paste them yourself.

IABot accepts at most 5000 pages per job, or 500 if you have fewer than 1000 edits.

## Seeing what changed

Later, click "See what changed". You see which pages have changed since you opened IABot, with a link to the difference. A job in the queue can take a long time.

Edits by IABot are not in the [Log](log.md), because the app did not make them itself.

## Tips

- Need an archive link for just one source? Ask the AI in the [editor](editing-a-page.md#asking-the-ai).
- Is a whole website gone, or for sale? Use ["A website is gone"](recipes.md#19-a-website-that-is-gone).
- To repair the dead links in one article, you can also use the "Repair dead links" button in the editor.

## What can go wrong?

- **The IABot buttons are greyed out.** You are in test mode, or you have not chosen any pages yet.
- **"These pages do not exist".** Correct the titles shown in the message. IABot would refuse them too.
- **"The Internet Archive did not respond."** This is usually temporary. Calculate the proposal again later.
