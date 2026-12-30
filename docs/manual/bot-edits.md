# Bot edits

**What is it for?** Making the same edit on many pages: a spelling mistake, a renamed category, a template that changes. The app works out a proposal for each page. You approve or reject it.

- [How a task works](#how-a-task-works)
- [Managing tasks](#managing-tasks)
- [Calculating proposals](#calculating-proposals)
- [Reviewing a proposal](#reviewing-a-proposal)
- [Saving automatically](#saving-automatically)
- [Reverting](#reverting)
- [Insight](#insight)
- [Moving, deleting and protecting](#moving-deleting-and-protecting)
- [Starting a task at a set time](#starting-a-task-at-a-set-time)
- [Starting a task from a shortcut](#starting-a-task-from-a-shortcut)
- [Tips](#tips)
- [What can go wrong?](#what-can-go-wrong)

![Reviewing a proposal](../screenshots/review.png)

## How a task works

A task is a list of pages with the edits you want to make on them. The steps are at the top:

1. **"1. List"**: which pages? See [Making lists](making-lists.md).
2. **"2. Edits"**: what should happen? See [Choosing edits](choosing-edits.md) and [Find and replace](find-and-replace.md).
3. **"3. Review"**: have proposals calculated, then approve or reject them. That is what this chapter is about.

There is also **"Insight"**, which shows what worked well. Press Alt+1 to Alt+4 to jump from one step to another.

## Managing tasks

This part of the app opens with "Tasks": for each task you see the first pages, the number of pages and how many are waiting for your review. Click a task to open it.

- **New:** click "New task". The task is named after its first source, such as "Category: Bridges". Click the title to rename it, also while a task runs. A name you typed yourself stays.
- **Import:** takes over a task from somebody else (`.json`), an AutoWikiBrowser settings file (`.xml`) or a text file (`.txt`).
- **Remove:** the task goes to the [trash](start-screen-and-tabs.md#the-trash) for 30 days, with its pages and proposals. What you published with it stays in the log. Only a task that is running cannot be removed: stop it first.
- **Back to the list:** click "All tasks".

Each tab holds one task. A new task or a copy gets its own tab if a task is already open.

Step 2 also has buttons for the whole task: "Save", "Discard changes", "Copy", "Export" and "Remove". "Export" puts the task in your downloads folder as a `.json` file, without the list of pages.

## Calculating proposals

1. Go to "3. Review".
2. Under "Until this many are ready", choose how many proposals you want in one round. The default is 25, the maximum 1000.
3. Click "Calculate proposals", or press F5.

In step 1 and 2, "Start task" does this right away: it saves your changes, goes to step 3 and calculates the proposals. Nothing is published until you approve it.

For each page, the app fetches the current text, applies your edits and sets the page ready if something changed. Pages where there is nothing to do go to "Skipped". The first proposal appears as soon as it is ready, so you don't have to wait for the rest. While the task is busy, a bar at the top shows how far it is, also if you leave the task and come back. Click "Stop" to stop.

With the AI the app works on three pages at the same time, and with dead links on four. So with a limit on your AI usage, the pages that are busy when you reach it are still finished. A model on your own computer and a program of your own get one page at a time.

If the task has an [AI instruction](choosing-edits.md#ai-instruction), the field is called "Pages per round". It then counts every page the AI looks at, including those without a change, because each page adds to your usage.

When you have handled the last proposal, the next round starts by itself. With AI it doesn't: you start it yourself.

## Reviewing a proposal

The pages are on the left, the difference is on the right. Above the difference you see what was done, for example "definately → definitely".

| What do you want? | Do this |
|---|---|
| It is right | "Approve and publish" (G or Ctrl+Enter). In test mode the button is called "Approve (test)". |
| It is right, but you want it under your own name | "Publish as" with your name. That one page is saved with your account for edits by hand, without a bot flag. You see this button when that is another account than your bot, and not in test mode. |
| It is wrong | "Reject" (A). If you like, fill in "Reason for rejecting (optional)". |
| One change is wrong | Click that change in the difference to undo only that one, or click ↶ for the whole line. |
| You want to improve something else | "Edit" (B), or click a line number to go to that line. All the [editor's tools](editing-a-page.md) that make sense here work here too. |
| You want to see what it will look like | "Preview" (V) |
| You want to know who did what | "History" (H) |
| The page has changed in the meantime | "Recalculate" |

You also see:

- **"Edit summary"**: you can change it for each page. Pressing Enter in this field approves the proposal.
- **"Minor edit"**: marks the edit as minor.
- **Warnings** in a coloured box, for example when a footnote has disappeared. The list then says "Attention." Always read them; see [Troubleshooting](troubleshooting.md).
- **"Apply the rules again"**: appears when you change the text yourself, and runs the rules of the task once more on your version.
- **"Back to the calculated text"**: drops your own changes.

### Drafts

If you change a proposal, the app keeps your version when you go to another page or screen, or close the app. The list then says "Draft". If you change the task later, pages with a draft keep the proposal that was calculated before. Choose "Recalculate" to drop the draft.

### Clicked too fast?

If you rejected something by mistake, click "Put back" below the list, or press Ctrl+Z.

### What do you want to see?

Under "Show" you tick which pages are in the list. You can tick several at once; each page then says which status it has. Only the choices that occur are offered:

| Choice | Meaning |
|---|---|
| "To review" | waiting for you |
| "Approved (test)" | approved in test mode, not published |
| "Published" | live on the wiki |
| "Reverted" | undone again by you |
| "Rejected" | with your reason |
| "Skipped" | not changed, with the reason |
| "Error" | something went wrong, with the message |

- With more than eight pages you get a search field. A list shows at most 500 pages.
- Is there no proposal to review, such as with "Skipped"? "Edit" opens the page in the editor in a tab of its own, so you can solve it yourself. The page stays in this list.
- "Recalculate all" puts all pages that you ticked back in the queue, except what is approved, published or reverted. Useful after you change your rules.
- "Export log" puts a table (`.csv`) with all the pages you handled in your downloads folder.

## Saving automatically

Once you trust your rules, you don't have to approve every page yourself.

> Review a number of proposals yourself first. Most wikis only allow automatic edits by approved bot accounts.

1. Fill in how many pages you want to go up to.
2. Click "Save automatically". You see which account will be used.
3. Confirm. The app calculates proposals and saves them straight away.

This is how it works:

- The app does not save pages with a warning, a draft or a choice you still have to make. They stay under "To review".
- It does not work with an AI instruction or for links to disambiguation pages. The button is not shown then.
- The pause between two edits and the emergency stop apply here too.
- "Pause" waits before the next page, until you click "Go on".
- "Stop" stops at once, even during the pause.
- After three errors in a row the app stops by itself.
- If Wikipedia cannot be reached for a while, the app tries again every minute for half an hour.
- In test mode nothing is published, so you can first see what would happen.

### Switching the computer off afterwards

While it is running, choose under "When this is finished": "Do nothing", "Put the computer to sleep" or "Shut down the computer". At the end you have sixty seconds to cancel. If you stopped it yourself, or something went wrong, the computer stays on. Keep the tab open, otherwise nothing happens.

On Windows the computer and the screen stay on while a task is running. You can turn that off in "Settings", under "General". On macOS and Linux you arrange this yourself.

## Reverting

**One page:** tick "Published" under "Show", open the page and click "Revert". Confirm with "Yes, revert on Wikipedia".

**The whole task:** tick "Published" and click "Revert everything", below the list. To prevent accidents, you first type how many pages it is about. The button is there from two published pages on, and not while you search in the list. There is the same pause between edits.

Reverting only works if later edits are not in the way. It also works while the emergency stop is on, but not in test mode.

## Insight

"Insight" shows, for each rule or part, how often you left the result "Unchanged", edited it, rejected it or reverted it. The "Right at once" column gives a percentage. If it is followed by ", check", fewer than half were right at once, over at least five pages. Have another look at such a rule.

Below that are your reasons for rejecting. The AI is given your six most recent rejections and changes as examples, so a clear reason helps. You can switch this off for each task.

## Moving, deleting and protecting

Above each page there are links: "Page", "Logs", "What links here" and "Watch". "Move, delete or protect" opens a small panel:

- **Move:** "New title", and the boxes "Move the talk page too" and "Leave no redirect behind".
- **Delete:** only a reason.
- **Protect:** "Who may edit", "Who may move" and "How long". This replaces the current protection.

"Reason for the log" is required for deleting and protecting, and optional for moving. Click "Carry out" and confirm.

This happens on the wiki right away, with your account for edits by hand. In test mode nothing happens. Only administrators can delete and protect, and your bot password or your permission through the browser must include that right.

## Starting a task at a set time

Click "Schedule" at the top of a task. The app then does the work by itself, for example every night. See [Scheduled tasks](scheduled-tasks.md).

## Starting a task from a shortcut

Give the app the name of a task when it starts:

- `--task "Name of the task"` opens that task.
- `--task "Name of the task" --start` also starts calculating proposals.

In Windows, right-click the shortcut, choose Properties and add this at the end of the Target box. Nothing is ever saved by itself this way. If the task does not exist, the app tells you there is no task with that name.

## Tips

- Start with a short list of ten pages. If everything is right, get the rest.
- With G, A and the arrow keys you can review quickly, without a mouse. See [Keyboard shortcuts](shortcuts.md).
- To spread the edits over several days, use "Split into tasks" in step 1.
- Give a rule a description. It goes into the edit summary, and reads better than "x → y".

## What can go wrong?

- **"No page was changed".** All pages were skipped. Tick "Skipped" under "Show" and read the reason. Often the text is in a template or footnote: see protected text in [Find and replace](find-and-replace.md).
- **The approve button is grey.** Nothing has changed, or you already approved the page in test mode. The reason is next to the buttons.
- **The page is back in the queue.** Somebody edited it in the meantime. Nothing was saved; have the proposal calculated again.
- **Saving stops after a message on your talk page.** That is the emergency stop. Read the message and click "Read, continue".
