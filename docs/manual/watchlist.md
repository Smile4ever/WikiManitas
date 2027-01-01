# Watchlist

The pages you follow on Wikipedia, what changed on them, and your notifications. Open "Watchlist" from the start screen. If something is new, the start screen also shows it under "Continue".

![The watchlist: the pages that changed on the left, the difference and a preview on the right](../screenshots/watchlist.png)

You have to be logged in. The app shows the watchlist of the account for edits by hand, on the wiki of the tab. You can also see the changes of [all your wikis](#all-your-wikis-in-one-list) together.

## Changes

On the left are the pages that changed, with who did it last. What you have not seen yet is bold. On the right you see the difference with your last visit, also if several people edited in between, and a list of those edits. Below the difference is a preview of the page after the change. The app looks back 49 edits at most.

| Choice | Meaning |
|---|---|
| "Last 7 days" | how far back: 1 to 30 days. Wikipedia itself keeps no more |
| "All pages" | or only articles, or only talk pages |
| "Only what I have not seen" | on by default |
| "Also bots" | shows pages where a bot was the last to edit |

Pages that you edited last yourself are not in the list. Moves, deletions and protections are, without a difference.

- **"Seen"** marks the page as seen and goes to the next one. Wikipedia then also shows it as seen. An edit that came in after the one on your screen stays new.
- **"Edit"** opens the page in the editor.
- **"Undo it in the editor"** takes only the last edit out of the text. You check the difference and publish it yourself.
- **"Thank"** thanks the last editor, in public. The app asks you to confirm only the first time. You can do it once for each edit; after that the button says "✓ Thanked".
- **"Mark as patrolled"** tells everybody that the edits you see have been checked, marks the page as seen and goes to the next one. See [Patrolling](fighting-vandalism.md#patrolling).
- **"Unwatch"** takes the page off your watchlist.
- **"Remind me"** brings the page back to your attention on a later day. See [Reminders](start-screen-and-tabs.md#reminders).
- **"Mark all as seen"** does that for the whole watchlist, also for pages your choices hide.

### All your wikis in one list

Do you follow pages on more than one wiki? Choose "All my wikis" at the top, next to the period. You then see the changes of your default wiki and of all the [other wikis](start-screen-and-tabs.md#other-wikis) in your list, newest first, with the wiki next to each page.

Everything works as in the list of one wiki, and happens on the wiki of the page: "Seen", "Edit", "Thank", "Unwatch" and the rest. "Mark all as seen" does that on every wiki in the list with something new.

If a wiki does not answer, or you cannot log in there, the others are still shown. A line above the list says which wiki is missing and why. Notifications and followed pages stay per wiki.

### Too much to read? Let the AI sort it

"Let AI look at ..." has the AI look at every change in the list that you have not seen. It puts them in this order, with one sentence of explanation:

| Judgement | Meaning |
|---|---|
| "Check first" | may need action, such as vandalism, a changed fact without a source, or a question waiting for an answer |
| "Worth a look" | new content, a discussion, or something the AI cannot judge |
| "Routine" | upkeep, such as layout, spelling or categories |

"Mark ... routine changes as seen" clears the last group in one go. That does not mark anything as patrolled. The AI can be wrong, so look through the routine changes now and then. For one page, use "AI judgement" below the difference. Moves, deletions and protections are not judged.

With a long list, this can use a lot of your AI allowance: choose a shorter period first, or set a limit per round in [Settings](settings.md).

## Notifications

Your last fifty notifications on this wiki, such as a reply, a mention, a thank-you or a reverted edit. The buttons open the pages that Wikipedia itself links to. If the notification is about an edit, you see its difference.

"Mark as read" does that on Wikipedia too. Notifications from other wikis are not in the list: open a tab on that wiki.

## Followed pages

Everything on your watchlist. Type in "Filter" to search it, click a title to edit that page, or tick pages and take them off your watchlist together. "Follow a page" adds one. A talk page always comes along with its page.

In the editor, "Watch" and "Unwatch" do the same for one page. Whether the pages you edit are added by themselves is under "Watchlist" in [Settings](settings.md).

### Letting the AI choose what can go

Under "What do you want to keep following?", describe your subjects and click "Have the AI tick what can go". The AI ticks the pages that clearly do not belong to them. With "Only what is ticked" you look through them; untick what you want to keep, and click "Unwatch". Nothing leaves your watchlist before that.

The AI only sees the titles, and only those that the filter shows. It does not know which pages you wrote or edited yourself, so mention those.

## Keys

J and K, or the arrow keys, go through the list. O is "Seen" or "Mark as read", B opens the editor. With the user script [Firepatrol](settings.md#user-scripts), M marks as patrolled and T thanks.

## What can go wrong?

- **"Your bot password may not read your watchlist."** or **"...your notifications."** Give it that right on Special:BotPasswords.
- **Marking as seen or as patrolled is refused.** The login has no right to that: "View and edit your watchlist" or "Patrol changes to pages".
- **Nothing changes.** In test mode the app marks nothing on the wiki.
