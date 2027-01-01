# Log

**What is it for?** Finding everything you published from the app, and reverting it if necessary.

You open it with "View or revert what you published" on the start screen, or with "Search".

## Searching

- Type in "Search in title or summary".
- Under "Type", choose "Edit", "Outdated sentence", "Vandalism", "New article" or "Wikidata".

You see the latest 500. Search to find older ones. Click a title to open the page, or "View change" to see the difference.

## Reverting

Click "Revert" at the end of a line and confirm with "Yes, revert". You cannot do this in test mode, and it only works if later edits are not in the way. You cannot revert a new article here.

To revert a whole task, go to that task: see [Tasks](tasks.md).

## Edits that somebody else undid

If somebody undid one of your edits, the log says so. At the top you see how many there are among the latest 200. "Show only these" shows just those edits. Look at them regularly: one of your rules may be wrong. A task that saves automatically [stops by itself](tasks.md#when-others-undo-the-edits) when this happens several times.

## What is not in the log?

Edits by IABot and messages on talk pages. Pages you moved, deleted or protected are not here either; you find those in the logs of the wiki itself.

## Edits per week

"Edits per week", at the top of the log and on the start screen, shows how many edits you published in each week, as a chart and as a table with the same numbers.

- Under "Show", choose "Kind of edit", "Per wiki" or "Still there or undone". With more than five wikis, the smallest are together under "Other wikis".
- Under "Period", choose the last 12, 26 or 52 weeks. A week begins on Monday.
- "Look up what was undone" asks the wikis which of your edits are still there. It looks up 1000 edits at a time, the newest first; click again for older ones. The app remembers the answer. An edit that you undid yourself is counted apart.
- "Not known" are edits you did not look up yet, and edits on pages that no longer exist.

### Your other edits

The app only knows what you published with it. Click "Get my other edits" to add what you did elsewhere, such as on the website of Wikipedia. The app then asks every Wikimedia wiki where your accounts have edits, and changes nothing there.

- It gets the edits of all your accounts that are in the app, in the last 52 weeks. With very many edits, the first time can take a few minutes. You can stop it; the next time it goes on from there.
- They are under "Other edits". With "Per wiki" they count with their wiki. Untick "Include other edits" to see only the edits from this app.
- From then on, the app gets the new ones by itself when you open this screen. The screen says until when they are included.
- Messages that you posted with this app, and edits that only undo another edit of yours, are also under "Other edits": for the wiki, those are edits too.
- Edits on pages that were deleted since are missing, because the wiki does not show them in your contributions.
- On a wiki that does not belong to Wikimedia, the app only asks that wiki itself.

What does it count?

- What you published from this app, from what is stored on this computer. The screen says since which day. Edits in test mode are not included.
- Edits you made elsewhere only after you clicked ["Get my other edits"](#your-other-edits).
- Until version 0.22, the app kept only the last edit of each page that you edited by hand. If you used an older version, earlier weeks can therefore show too few edits. The screen says until which day.
- An edit that you revert in the app stays one edit, under "Undone by you". With your other edits included, the revert itself is one of those.

## Exporting

Click "Export", next to "Type", to save a table (`.csv`) in your downloads folder. It has everything that matches your search and type, not only the 500 on the screen. A spreadsheet such as Excel or LibreOffice opens it. Not on Android.

| Column | What is in it |
|---|---|
| `time_utc` | date and time, in UTC |
| `wiki` | the wiki, or `www.wikidata.org` |
| `title` | the page or item |
| `type` | edit, outdated sentence, vandalism, new article or wikidata |
| `summary` | the edit summary |
| `revision` | the number of the edit; after reverting a page, that of the revert |
| `account` | who published it. Empty for edits from before version 0.22 |
| `reverted` | "yes" if you reverted it in the app. Edits that somebody else undid are not marked here |

A `'` before a title or summary that starts with `=`, `+`, `-` or `@` keeps a spreadsheet from reading it as a formula.

You can also save a table for one task, with the pages that were skipped or rejected too: in the task, choose "3. Review" and click "Export log".
