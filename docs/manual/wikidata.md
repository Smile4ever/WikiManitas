# Wikidata

**What is it for?** Wikidata stores data that all Wikipedias share. Here you link articles, fill in labels and descriptions, compare an infobox and add statements with a source.

- [Terms](#terms)
- [Checking a list of articles](#checking-a-list-of-articles)
- [Linking or making a new item](#linking-or-making-a-new-item)
- [Comparing with the infobox](#comparing-with-the-infobox)
- [Adding a statement](#adding-a-statement)
- [Putting values into an article](#putting-values-into-an-article)
- [Conflicts and reverting](#conflicts-and-reverting)

![Comparing an infobox with Wikidata](../screenshots/wikidata.png)

## Terms

- An **item** is a subject, with a number such as Q1296 (Ghent).
- A **label** is the name in one language. A **description** is a short explanation, such as "stad in Oost-Vlaanderen" (city in East Flanders).
- A **statement** is a piece of data: a property (P569, date of birth) with a value.

You can only write to Wikidata from your default wiki. It always happens one item at a time, after a click.

## Checking a list of articles

1. Choose "Wikidata" on the start screen. Paste titles, have them suggested or take them from a task. At most 500 at a time.
2. Click "Check on Wikidata".
3. You see which articles have no item, no Dutch label or no Dutch description. Under "Show" you choose "Where something is missing" or "All pages".
4. Fill in what is missing and click "Save". Enter saves the line and goes to the next one.

If you want help with the descriptions, click the button for an AI description. Read each suggestion and save it yourself. A description is short (at most 250 characters), usually starts with a lower-case letter and has no full stop at the end.

If you check again, what you typed but have not saved yet is kept.

## Linking or making a new item

If it says "Not linked to Wikidata.", click "Find item". The app searches by name in Dutch and English, and for the same title in four other Wikipedias.

- **If the right item is there**, click "Link". First make sure that it really is about the same subject.
- **If it does not exist yet**, say what it is under "The new item is a", such as a human, municipality or film. Fill in a description, click "Create new item" and confirm with "Yes, does not exist yet".

> You cannot revert a new item. So search carefully first.

## Comparing with the infobox

Click "Compare infobox" in the list, or "Wikidata" in the editor and then "Compare with the infobox". Each field the app recognises is shown next to the item. For each field you choose:

- "Put into the article": the value from Wikidata goes into your text
- "Add to Wikidata": the value from the article goes to Wikidata, with a source

A difference does not mean that Wikidata is right. Check the source.

## Adding a statement

1. Click "Add statement".
2. Choose a "Property", for example population, and fill in the value.
3. Choose a "Source" from the footnotes of the article, or "Other address".
4. Click "Add to Wikidata".

A source is required, except for images, "instance of", the official website and identifiers. Wikipedia and Wikidata themselves do not count as a source.

If there is already a different value, the app asks whether you are sure: "Add anyway". For a new number with a date you can tick "This is the current value: give it priority". The old value stays.

Some things are better done on Wikidata itself: coordinates, dates before 1583 and numbers with a unit the app does not know.

## Putting values into an article

**By hand.** The "Wikidata" button in the editor shows each value with its date and source. Click a value to insert it. "With footnote" puts the source into the article too. "Imported from Wikipedia" does not count as a source.

**In many articles.** In a task, `%%wikidata:P569%%` as a template value fills in that piece of data. See [Choosing edits](choosing-edits.md).

**Making a list.** With conditions such as `P27=Q31; P18=` you get articles from Wikidata. This example finds Belgians without an image. See [Making lists](making-lists.md).

## Conflicts and reverting

If somebody changed the item in the meantime, the app overwrites nothing. You see "Wikidata now shows something else". Check the article again.

You can revert an edit to an existing item from the [Log](log.md).

## What can go wrong?

- **"This date is unreadable."** Write the date in Dutch, for example 3 mei 1950, mei 1950 or 1950.
- **"This number is unreadable."** Write for example 265.086 or 12,5, as in Dutch: a full stop for thousands, a comma for decimals.
- **"This is already on Wikidata".** There is nothing to do.
- **"The query took too long or failed."** Make the conditions stricter or lower the maximum.
