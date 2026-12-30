# Scheduled tasks

**What is it for?** Work that comes back, such as checking new pages every night. The AI or a script does it by itself at the time you choose, always with your bot account. You see how far it is and what came of it.

- [What you need](#what-you-need)
- [Scheduling a task](#scheduling-a-task)
- [Following the work](#following-the-work)
- [What keeps it safe](#what-keeps-it-safe)
- [What can go wrong?](#what-can-go-wrong)

This part is on the start screen. On Android it is not there.

## What you need

- **A bot account.** Log in with it in "Settings", under "Accounts", and choose it for bot edits. The app asks the wiki whether that account has the bot flag. Without it, scheduled tasks do not run. You ask for the flag on the wiki itself.
- **The app must be open** and the computer on. "Settings" has a choice under "General" to open the app when you log in. On Windows the computer and the screen stay on during a run, but between runs the computer can go to sleep. If the app was closed or the computer slept at the set time, the task runs once, soon after the app is there again.

In test mode everything runs without the bot flag, and nothing is published. That is a good way to try a task first.

## Scheduling a task

Click "New scheduled task" and answer four questions:

1. **"What should happen?"**
   - "Improve articles with AI": tick what the AI should improve. See [Improving articles](#improving-articles).
   - "Find dead links, and add an archived version": the same work as in [Link maintenance](link-maintenance.md). If the wiki has a category for articles with dead links, it is filled in already under "On which pages?"
   - "Update software versions on Wikidata": see [Software versions](#software-versions).
   - "The AI, with an instruction of your own": write what it should do on each page.
   - "A script on this computer": a program that gets the wikitext and prints the new wikitext. See [Choosing edits](choosing-edits.md).
   - "A task that you already have in Bot edits": also for find and replace and the other corrections. No task yet? "New task" makes one in Bot edits. Set it up there and click "Schedule" at the top: you come back here with that task chosen, and what you had filled in is still there.
2. **"On which pages?"** Choose where new pages come from before each run, such as a category or a search. Pages that are in the list already are not added again. A page that the task already published is not done a second time. Pages that were skipped are only looked at again if you tick that box.
3. **"When?"** Every day, on certain days, every so many hours, or one time. With "One time" there is a button "Now": the task then starts as soon as you save. Also fill in how much it may do in each run; zero means no limit. With the AI that is the number of pages it looks at, because each page adds to your usage.
4. **"What happens with the edits?"**
   - "Keep them for me": they wait in [Bot edits](bot-edits.md), under "Review".
   - "Publish by itself": they go to the wiki with the bot account. First confirm that the wiki approved your bot for this work.

For a simple find and replace you can also ask the [AI chat](using-ai.md#ai-chat): it fills in a proposal, and you start or schedule it with one click.

With the source "External link", each run looks for pages with a link to that address. Without a path, such as `example.org`, that is the whole site.

A new scheduled task is also in Bot edits. There you can change its edits and its list. "Schedule" at the top of a task in Bot edits schedules that task.

### Improving articles

Under "What should be improved?" you choose the parts, such as spelling, long sentences, promotional wording or sources for sentences without a footnote. The instruction for the AI is made from the parts that you tick, and nothing else. In "Something else" you can add a wish of your own. Unfold "What the AI gets to read" to see the whole instruction.

- "Dead links" in this list is done by the app itself, without the AI.
- Looking for sources uses more of your allowance. An edit with a new source always waits for you, because you have to read the source.
- With "Change" you choose other parts later. If you changed the instruction yourself in Bot edits, the parts are no longer there, and you go on changing it in Bot edits.

### Software versions

The app looks for [new software versions](wikidata.md#new-software-versions) at the time you choose. There can be one such task. It has no list of pages and is not in Bot edits.

- **"Keep them for me":** the new versions wait in "Software versions", where you save them one by one. This needs no bot account.
- **"Publish by itself":** the bot account saves them on Wikidata. It needs a bot flag on Wikidata itself; one on your own wiki is not enough. Only what is certain is published. That is so if the release is on GitHub, in the repository that the item names, or if you chose or saved the item of that program yourself before. The others wait for you, and "What it did" says why. If somebody removes a version that the app added, the app does not put it back.

## Following the work

Each task shows when it runs next, or "Starts after the current task" when it waits for another one, and how the last run went: how many pages were published, are waiting for you, were skipped or went wrong. During a run there is a bar with the progress, the percentage and the page it is working on. The title of the window and the tab "Scheduled tasks" start with that percentage, or with "Paused", and the button in the taskbar fills up. The line at the bottom of the window shows it too, on every screen, and so does the task itself in Bot edits. If you are in another program when the run ends, a notification of your system says how it went. You can turn that off in "Settings", under "General".

When a task publishes by itself, all pages of the run begin under "To review", and that number goes down as they are done. The number on the button "Review" is what really waits for you.

| Button | What it does |
|---|---|
| "Run now" | starts right away, or as soon as another task is finished |
| "Pause" and "Go on", during a run | the run waits before its next page, and goes on where it was. When you close the app during a run, it first asks whether you are sure, because the run then stops |
| "Stop" | stops the run that is busy |
| "Review" | opens the edits that wait for you |
| "Pause" and "Go on", between runs | the task stays, but does not start by itself |
| "Change" | other pages, another time or another choice for the edits |
| "What it did" | the pages of the last run with the result, and the earlier runs |
| "Remove" | puts the schedule in the [trash](start-screen-and-tabs.md#the-trash) for 30 days. The task stays in Bot edits |

What was published is also in the [log](log.md), where you can revert it.

## What keeps it safe

- Every edit is made with the account for bot edits and marked as a bot edit. If that account changes during the work, the run stops.
- The [emergency stop](safety-and-privacy.md#the-emergency-stop) is always on for scheduled tasks, also if you switched it off: a message on the talk page of the bot stops the publishing.
- Edits with a warning are never published by themselves. They wait for you.
- What was already waiting for your review before the run is not published by a task with the AI.
- If you later add an AI instruction to a task that publishes by itself, it stops until you save its schedule again.
- After three failed runs in a row, a task pauses itself. Having no internet does not count.

> With "Publish by itself", nobody checks what the AI writes. Many wikis do not allow that. Start with "Keep them for me", and look at a good number of edits first.

## What can go wrong?

- **"... has no bot flag on ..."** The wiki does not know this account as a bot. Ask for the flag on the wiki, or choose another account in "Settings", under "Accounts".
- **It started later than planned.** Only one task runs at a time. A scheduled task waits until the other one is finished.
- **"Links to disambiguation pages".** There you choose yourself where a link goes, so such a task can only keep its proposals for you.
