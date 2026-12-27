# Fighting vandalism

**What is it for?** Checking recent changes, the most suspicious ones first. You revert what is no good, improve what can be better, and thank people who do good work.

- [Step by step](#step-by-step)
- [Which changes do you see?](#which-changes-do-you-see)
- [What do you know about the change?](#what-do-you-know-about-the-change)
- [Deciding](#deciding)
- [Sending a message](#sending-a-message)
- [Help from the AI](#help-from-the-ai)
- [When somebody got there first](#when-somebody-got-there-first)
- [Correcting a mistake](#correcting-a-mistake)

![Fighting vandalism: changes sorted by risk on the left, the difference on the right](../screenshots/vandalism.png)

## Step by step

1. Open "Fighting vandalism". The recent changes are fetched right away.
2. On the left they are sorted by risk, highest first. Click one.
3. On the right you see the difference, and below it the page after the change.
4. Choose "Revert" (T), "All right" (O) or "Edit" (B).
5. The next change appears. Use the arrow keys or J and K to move through the list.

> The risk score comes from Wikimedia (Lift Wing, `revertrisk-language-agnostic`) and estimates how likely a change is to be reverted. It is often wrong. Always look for yourself.

## Which changes do you see?

| Choice | Meaning |
|---|---|
| "All articles" or "My watchlist" | ordinary articles only, without edits by bots |
| "Number" | 1 to 500, normally 100 |
| "Only without account" | only edits by people who were not logged in |
| "Only what is not patrolled yet" | see [Patrolling](#patrolling); only shown if you may do that |
| "Follow live" | adds new changes to the list every minute |
| "Get changes" | fetches the latest changes |

If you change one of the first three, the app fetches the list again. What the AI has already judged is kept for as long as the change is in the list.

A risk of 90% or more stands out in the list. Only Wikipedias have the score, not the sister projects.

## What do you know about the change?

Below the title you see who made the change, and what the app knows about that user:

- how long the account has existed
- whether it is blocked
- how many of the last fifty edits were reverted
- the latest subjects on the talk page, so you can see whether somebody has already warned the user

"Other changes by", followed by the name, shows what else that user did. If several edits were reverted, "Ask for a block" opens the page for requests to administrators in your browser. The button is there on the wikis where the app knows that page: Wikipedia in Dutch, English, simple English, German, French, Spanish, Italian, Portuguese, Polish, Swedish, Russian, Japanese, Chinese, Arabic, Indonesian, Catalan and Norwegian, and Wikimedia Commons.

## Deciding

**"Revert"** removes all consecutive changes by that user. If there is more than one, the app tells you how many. It only works if nothing has changed in the meantime. You can edit the "Summary when reverting". The app proposes the standard text of the wiki, in its language. In test mode the button is called "Revert (test)" and nothing happens on the wiki.

**"All right"** takes the change off the list. Nothing changes on the wiki, unless the button says "All right, patrolled".

**"Edit"** opens the page in its own tab, with the AI judgement next to it if there is one. This is useful for a change that should stay but could be better.

**"All right & edit"** does both: it takes the change off the list and opens the page.

**"Thank"** sends the author a thank-you. It is public and cannot be undone, so the first time the app asks you to confirm: "Yes, thank publicly". After that, one click is enough. The change then counts as all right. You cannot thank bots.

### When there is nothing to go back to

If this user is the only one who has edited the page, for example a new article, you cannot revert. You see the latest change and can mark it as all right, edit it or thank the user. If the page does not belong on Wikipedia, request its deletion there.

The app looks back fifty edits at most. If all of them are by the same user, revert on Wikipedia itself.

## Patrolling

On some wikis, such as the Dutch Wikipedia, editors mark changes as patrolled, so that others do not have to check them again. If your account may do that, the list shows "Not patrolled yet" and the button says "All right, patrolled". One click then also marks the change as patrolled, with the other changes in a row by the same user. "Revert" and "All right & edit" do so too.

Everybody can see that in the log of the wiki, and it cannot be undone: "Put back" only puts the change back in your list. In test mode nothing is marked.

## Sending a message

After reverting, the app asks whether you want to give an explanation. Click "Write message". You read the text and send it yourself, with "Post on talk page". If you change your mind, choose "Do not send".

The suggested subject and first sentence are in the language of the wiki. The app knows them in fourteen languages; in another language you get an English subject and write the text yourself.

If the suggested text ends in an unfinished sentence, finish it first. If the AI called the change vandalism, the app does not suggest a message.

## Help from the AI

- **One change:** click "AI judgement". The AI says "Vandalism", "Good faith", "All right" or "Uncertain", and explains why.
- **Several at once:** set the lowest score under "AI from risk (%)" (normally 50) and click the button that lets the AI look at them. The button shows how many there are.
- **Your own question:** click "Ask AI". A conversation opens about this change. The AI can also look at the user's other edits and the talk pages, and propose a message. See [AI chat](using-ai.md#ai-chat).

If the AI makes a suggestion, "Work out in the editor" turns it into actual edits. You choose for each edit whether it goes into the text. Nothing is published until you click "Publish".

The AI never decides. Only you can revert.

## When somebody got there first

If somebody edited the page after this change, you can no longer simply revert it. The app finds out what happened:

- **The change is already gone.** You don't need to do anything: click "Remove from list" or "All right".
- **The change may still be there.** You then have three buttons:
  - "View newest change" shows what happened last.
  - "Undo it in the editor" takes only that one change out of the newest text. What others wrote afterwards stays.
  - "Compare with before, on Wikipedia" opens the difference in your browser.

## Correcting a mistake

- **Clicked "All right" too quickly:** "Put back", below the list, returns the last change to it.
- **Reverted by mistake:** click "Undo" above the list. You can undo older reverts from the [Log](log.md). That only works if later edits are not in the way.

## Tips

- If you already reverted the same page in the past 24 hours, the app warns you. Discuss it first, to avoid an edit war.
- When in doubt, assume good faith. "Edit" or a message often helps more than a revert.

## What can go wrong?

- **The changes have no score.** Wikimedia's service is not answering. Wikimedia is gradually phasing out addresses on api.wikimedia.org. If the problem persists, change the "Address of the risk service (Lift Wing)" in "Settings", under "Advanced".
- **"Your bot password may not read your watchlist."** Give it that right on Special:BotPasswords.
- **The username is hidden.** The app then cannot tell which changes belong together. Look at them on Wikipedia.
