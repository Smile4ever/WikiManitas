# Assessing articles

**What is it for?** Finding out what could be better in an article, or in a set of articles, and fixing it point by point. The app does not give a grade. Whether the sources say what the article says, the AI can [check](#checking-the-sources) if you ask. This part works on every wiki: choose the wiki on the start screen.

The screen has three steps, at the top: **"1. Choose articles"**, **"2. Check"** and **"3. Improve"**. You can always go back to an earlier one.

## One article

1. Enter the title or paste the address, and click "Next".
2. Click "Check". To look for dead links as well, first tick "Also look for dead links (slower)".

With the keyboard, press Enter twice. The article opens in the editor, with its points next to it.

![An article in the editor, with the points to improve on the right](../screenshots/points.png)

On a phone you begin with the text. Tap "Points to improve" at the bottom to see the points on the whole screen. "Show" or a suggestion of the AI brings you back to the text, and so does "Close".

## Several articles

1. Click **"Several articles"** and choose how you get them, at most 200 at a time: "Paste titles", "Suggest pages", "From a category or Quarry" or "Waiting pages of a task". The titles are in the field below it, where you can still change them. Then click "Next".
2. Click **"Check"**. To look for dead links as well, tick "Also look for dead links (slower)".
3. The article that needs the most work opens in the editor right away, with its points next to it.
4. Click **"Have the AI check it too"** above the points if you want the AI to look as well.
5. Need more room, for "Ask AI" for example? Click the heading "Points to improve" to fold the points away, and again to bring them back.
6. Fix the points and publish the page yourself. Is there nothing to do? Click "All right", and the next article opens.

Above the points in the editor you see which article of the list this is. "Back to the list" takes you to step 3, "Improve", in the tab "Assess articles". That tab keeps the list, with the articles that need the most work first. Click one to open it in the editor. With the arrow keys, or J and K, you only read its points and the article itself; "Improve" (B) then opens the editor.

Want to do other articles? Click "1. Choose articles". If you paste several titles in the field for one article, "Several articles" opens by itself.

## What does the app look for?

| Kind | What it is about |
|---|---|
| "Sources" | no footnotes at all, or paragraphs without a footnote |
| "Outdated" | sentences with phrases such as "currently" or "will in 2009" |
| "Maintenance" | templates with which others already asked for improvement |
| "Introduction" | too short, or the subject is not in bold |
| "Structure" | long paragraphs, or a long article with hardly any headings |
| "Missing" | an image, infobox, category, link to Wikidata, or links from other articles |
| "Dead links" | if you ticked that box |
| "Markup" | mistakes in the wikitext |
| "Wikify" | hardly any links, HTML or Markdown, and on the Dutch Wikipedia months with a capital |

### On other wikis

The app knows the maintenance templates and the headings of the end of an article on the Wikipedias in Dutch, English, German, French, Spanish, Italian, Portuguese, Polish, Swedish, Russian, Japanese, Chinese, Arabic and Indonesian. What it cannot know for certain it leaves out, so you may miss a point there:

- An infobox is not reported as missing on the Italian, Russian, Japanese and Chinese Wikipedia, where many infoboxes have a name of their own, nor on a Wikipedia in another language.
- Maintenance templates are not reported on a Wikipedia in another language.
- On a wiki that is not a Wikipedia, such as Wiktionary, the app does not look at footnotes, introduction, structure, image and infobox.

### Adding the AI

"Have the AI check it too" is above the points in the editor, and in the list. In the editor the AI looks at the text as you have it at that moment. It looks at neutrality, structure, readability, contradictions and missing parts. The app leaves out points with a quote that is not in the article. Points from the AI are marked "AI".

In the editor the AI then proposes edits right away, in "Ask AI", for the points it can solve without new facts. You decide on each edit. For a point that needs a source or a choice of yours, it says so. This is a second question to the AI, so it uses a little more of your allowance. In the list you only get the points; open the article to work on them.

### Checking the sources

"Check the sources" is above the points in the editor, with the number of sentences that can be checked. The AI reads the source behind each one, and adds a point if the source says only a part of it or nothing of it. A message says how many could not be checked, for example because a page does not load. It takes a while and uses more of your allowance than other questions; "Stop" at the bottom keeps what was found so far. What was checked is remembered for 90 days.

You also get a point if a sentence looks like the text of its source. "Check source" with that point shows both [next to each other](editing-a-page.md#text-that-looks-copied). Sources that were checked before version 0.22 are not looked at for this until their 90 days are over.

A point is a reason to look, not proof of a mistake. See [Does the source say this?](editing-a-page.md#does-the-source-say-this)

## Working with the points

In the editor, each point has buttons:

- **"Show"** takes you to the place in the text.
- **"AI suggestion"** asks for an edit. You decide on each edit yourself.
- **"Find sources with AI"** appears with points about sources. The app does not offer to write text there: you have to read a source yourself.
- **A button for the right tool**, such as "Image", "Template", "Wikidata", "Repair dead links" or "Link from other articles".
- **"Done"** is a box you tick when you have dealt with the point. The app ticks it itself when your text no longer has the problem, for example when an article without footnotes gets one. It also ticks a point when you apply the edit of the AI for it; if there are several edits for one point, once you have decided about all of them. Undoing the edit opens the point again. Dead links you always tick yourself.

As long as the article is open in a tab, the list shows how many points are still open. Points that are done disappear from the list; the article itself stays.

## Nothing to do?

Click "All right" (O), in the list or next to the points in the editor. Nothing is published and the next article opens. The article moves to "All right" at the bottom of the list. Unfold that and click the article if you want to look at it again; "Undo" brings it back.

"Check again" looks once more and keeps the points from the AI. If the app finds different points, an article that was all right is opened again by itself.

If a title does not exist, you can start on it right away with "Start new article", or take it off with "Remove from the list".

## Tips

- Start with the points that need no knowledge of the subject: markup, dead links, category.
- No points found does not mean the article is fine. Read it.
- A missing infobox is not always a shortcoming. Not every subject needs one.

## What can go wrong?

- **"The page is too long for the AI instruction."** The ordinary check still works.
- **A point is not right.** The app measures simple things. Tick it off and move on.
