# Wikidata

**What is it for?** Wikidata stores data that all Wikipedias share. Here you link articles, fill in labels and descriptions, compare an infobox and add statements with a source.

- [Terms](#terms)
- [Checking a list of articles](#checking-a-list-of-articles)
- [Linking or making a new item](#linking-or-making-a-new-item)
- [Comparing with the infobox](#comparing-with-the-infobox)
- [Adding a statement](#adding-a-statement)
- [Opening a whole item](#opening-a-whole-item)
  - [Choosing coordinates on a map](#choosing-coordinates-on-a-map)
- [New software versions](#new-software-versions)
- [Putting values into an article](#putting-values-into-an-article)
- [Conflicts and reverting](#conflicts-and-reverting)

![Comparing an infobox with Wikidata](../screenshots/wikidata.png)

## Terms

- An **item** is a subject, with a number such as Q84 (London).
- A **label** is the name in one language. A **description** is a short explanation, such as "capital of the United Kingdom".
- A **statement** is a piece of data: a property (P569, date of birth) with a value.

This works on every wiki. The wiki of the tab decides the language: on the French Wikipedia you fill in French labels and descriptions, and you see dates and numbers the French way. Saving always happens one item at a time, after a click.

Words in a Wiktionary have no items on Wikidata, so you cannot link them.

## Checking a list of articles

1. Choose "Wikidata" on the start screen. Paste titles, have them suggested or take them from a task. At most 500 at a time.
2. Click "Check on Wikidata".
3. You see which articles have no item, no label or no description in the language of the wiki. Under "Show" you choose "Where something is missing" or "All pages".
4. Fill in what is missing and click "Save". Enter saves the line and goes to the next one.

If you want help with the descriptions, click the button for an AI description. Read each suggestion and save it yourself. A description is short (at most 250 characters), usually starts with a lower-case letter and has no full stop at the end.

If you check again, what you typed but have not saved yet is kept.

## Linking or making a new item

If it says "Not linked to Wikidata.", click "Find item". The app searches by name in the language of the wiki and in English, and for the same title in four other Wikipedias.

- **If the right item is there**, click "Link". First make sure that it really is about the same subject.
- **If it does not exist yet**, say what it is under "The new item is a", such as a human, municipality or film. Fill in a description, click "Create new item" and confirm with "Yes, does not exist yet".

> You cannot revert a new item. So search carefully first.

## Comparing with the infobox

Click "Compare infobox" in the list, or "Wikidata" in the editor and then "Compare with the infobox". Each field the app recognises is shown next to the item. For each field you choose:

- "Put into the article": the value from Wikidata goes into your text
- "Add to Wikidata": the value from the article goes to Wikidata, with a source

A difference does not mean that Wikidata is right. Check the source.

The app knows the usual names of fields in Dutch, English, German, French, Spanish, Italian, Portuguese, Polish, Swedish, Russian, Japanese, Chinese, Arabic and Indonesian. It also recognises a field with exactly the name of a property that the item has. It leaves out fields it is not sure about. So on other wikis you see fewer fields, and on the Italian Wikipedia the template `Bio` is not compared.

"Check yourself" means that the app cannot read the value, for example a date in a language it does not know, or a number in another unit.

Outside the Dutch Wikipedia, a number goes into the infobox without a separator for thousands and without a footnote, because many templates count with it.

## Adding a statement

1. Click "Add statement".
2. Choose a "Property", for example population, and fill in the value.
3. Choose a "Source" from the footnotes of the article, or "Other address".
4. Click "Add to Wikidata".

Write numbers the way your wiki does: `265.086` on the Dutch Wikipedia, `265,086` on the English one. `265086` always works.

A source is required, except for images, "instance of", the official website and identifiers. Wikipedia and Wikidata themselves do not count as a source.

If there is already a different value, the app asks whether you are sure: "Add anyway". For a new number with a date you can tick "This is the current value: give it priority". The old value stays.

For a date before 1583 you can choose the calendar below the field. For coordinates, numbers with another unit and more qualifiers, [open the whole item](#opening-a-whole-item).

## Opening a whole item

You can see and change everything about an item: the names in every language, the statements with their qualifiers and sources, and the pages on wikis. There are several ways to open one:

- fill in a name or number at "Open an item" on the Wikidata screen
- type the number, such as `Q84`, in the start screen or "Search"
- click the name of the item in the list or in the editor
- [open it from your browser](start-screen-and-tabs.md#opening-a-page-from-your-browser)

![An item: names in several languages, and its statements](../screenshots/item.png)

**Names.** You see the languages you probably need. "Show all languages" shows the rest, and "Add language" adds one. "All languages" is for a name that is the same everywhere, such as that of a person. Put `|` between two names at "Also known as". Each language has its own "Save".

**Statements.** Click "Edit" next to a value. You can change the value, the rank, the qualifiers and the sources. What you don't touch goes back exactly as it was. "Add value" adds another one, "Add statement" lets you choose a property first. A new statement needs a source.

![Changing a statement: value, rank, qualifiers and sources](../screenshots/item-statement.png)

- The rank "Preferred" means that this is the current or best value. "Deprecated" is for a value that a source gives but that is wrong. Don't remove an old value that was right: give the new one "Preferred".
- Write a date as `1950-05-03`, `1950-05` or `1950`. Vaguer is possible too: `1950s`, `19th century` or `2nd millennium`.
- For a date before our era, write `44 BC`, `15 March 44 BC` or `7th century BC`. `-44` also means 44 BC, as on Wikidata. Forms in other large languages work too, such as `44 v.Chr.`, `XIXe siècle` and `siglo VII a. C.`
- Below such a date you see how the app reads it, with the first and last year of a decade or century. `1900s` is the decade, 1900 to 1909; for the hundred years, write `20th century`.
- Before 1583 the app takes the Julian calendar, as Wikidata does. Untick "Julian calendar" if the source uses the Gregorian one.
- Write a number without a separator for thousands: `265086` or `12.5`.
- Write coordinates as `51.0536, 3.7253`, or click ["Choose on a map"](#choosing-coordinates-on-a-map).

**Pages on wikis.** Here you link the page of each wiki, for example `dewiki` and "London".

Every "Save" is an edit of its own, which you can revert from the [Log](log.md). In test mode nothing is saved, and what you typed stays.

### Choosing coordinates on a map

"Choose on a map" is below the field for coordinates.

1. Move the map by dragging it, and zoom with the wheel, two fingers or the buttons. With the keyboard you use the arrows, `+` and `-`. To start near a place, type the title of an article about it and click "Go there".
2. Click the exact place. With the keyboard, `Enter` chooses the middle of the map.
3. Click "Use this place". Nothing is saved yet.

The more you zoom in, the more decimals the coordinates get. So zoom in far for a statue, and less for a city.

In the editor you find the same button under ["Template"](editing-a-page.md#template-help), for `{{coord}}` and for an infobox with coordinates. It leaves alone what the app does not understand, such as degrees and minutes in separate parameters.

The map comes from OpenStreetMap, and only when you open it: see [What goes to whom?](safety-and-privacy.md#what-goes-to-whom)

### What is not possible

Only on Wikidata itself: dates vaguer than a millennium, lexemes, merging items, and making an item that does not belong to an article.

## New software versions

Wikidata has the current version of many programs, and Wikipedias show it in their infoboxes. This part helps to keep it up to date.

1. On the Wikidata screen, click "Software versions", and then "Find new versions". The app reads the latest articles of Tweakers, a Dutch website that writes about new versions every day. That is about forty, so the last few days.
2. Under "Newer than on Wikidata" you see what can be added. Check that the item is the right program: click its name to see it. If it is not, click "Other item".
3. The app looks up the days of release by itself. It looks at GitHub if the item names a repository there. Otherwise it opens the article on Tweakers in a hidden window, and follows the link to the source. If Tweakers asks for your privacy choice, that window appears. Make your choice there; the app goes on by itself. It does this once for each version. To try again for those without a day, click "Look up the days of release".
4. Next to "Day found at" you see on which page the day is. Check it if you are not sure. If no day was found, fill in "Day of the release" yourself, or leave it empty. The day of the article is not used, because Tweakers may write about a version days later.
5. Click "Save".

The app adds the version as a stable version, with the page of the maker and the article as its sources, and gives it priority. The version that had priority stays, as a normal value.

**Every day by itself.** Tick "Look once a day while the app is open", and the start screen shows under "Continue" how many new versions wait for you. The app looks when you open it, or as soon as 20 hours have passed since the last time; the screen shows from when. To be sure that the app is open, let it [open when you log in to your computer](settings.md#general). The app only looks; you still save each version yourself. To choose the time, or to have a bot save what is certain, make it a [scheduled task](scheduled-tasks.md#software-versions). The list of Tweakers goes back a few days, so you miss nothing if you skip a weekend. A version you did not save stays in your list for a month. The day of release is filled in already when the item names a repository on GitHub. The app looks up the others when you open "Software versions".

**No item with a version found.** The app only picks an item itself if that item already has a version, because a name such as "fish" is not only a program. Click "Choose item" if you know that there is one. The app remembers your choice.

**Nothing to add.** Here is everything the app leaves alone, with the reason:

- Wikidata has this version already, or a newer one. Sometimes Wikidata follows another edition, such as the app for phones.
- The item has several current versions, for example one per system. Open the item and add the version there.
- It is a beta or another version to try out.
- The title is about more than one version.

## Putting values into an article

**By hand.** The "Wikidata" button in the editor shows each value with its date and source. Click a value to insert it. "With footnote" puts the source into the article too, with the citation template of the wiki. If the app does not know that template, it writes the address and the title. "Imported from Wikipedia" does not count as a source.

**In many articles.** In a task, `%%wikidata:P569%%` as a template value fills in that piece of data. See [Choosing edits](choosing-edits.md).

**Making a list.** With conditions such as `P27=Q145; P18=` you get articles from Wikidata. This example finds British people without an image. See [Making lists](making-lists.md).

## Conflicts and reverting

If somebody changed the item in the meantime, the app overwrites nothing. You see "Wikidata now shows something else". Check the article again.

You can revert an edit to an existing item from the [Log](log.md).

## What can go wrong?

- **"This date is unreadable."** Write for example 1950-05-03, 1950-05, 1950, 1950s, 19th century or 44 BC. A date in words works too, such as 3 May 1950, if the app knows the months in the language of the wiki.
- **"This number is unreadable."** Write for example 265086 or 12.5, without a sign for thousands. If it can mean two things in the language of the wiki, the app asks.
- **"This is already on Wikidata".** There is nothing to do.
- **"The query took too long or failed."** Make the conditions stricter or lower the maximum.
