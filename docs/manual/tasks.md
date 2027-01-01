# Tasks

**What is it for?** Making the same edit on many pages: a spelling mistake, a renamed category, a template that changes. The app works out a proposal for each page, and you approve or reject it. A task can also start by itself, for example every night. It works with your own account or with a bot account.

- [How a task works](#how-a-task-works)
- [Managing tasks](#managing-tasks)
- [Calculating proposals](#calculating-proposals)
- [Reviewing a proposal](#reviewing-a-proposal)
- [Approving identical changes together](#approving-identical-changes-together)
- [Saving automatically](#saving-automatically)
- [A trial first](#a-trial-first)
- [When others undo the edits](#when-others-undo-the-edits)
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
3. **"3. Run"**: when? Start the task yourself, or have it start [by itself at set times](scheduled-tasks.md).
4. **"4. Review"**: approve or reject the proposals.

There is also **"Insight"**, which shows what worked well. Press Alt+1 to Alt+5 to jump from one step to another.

## Managing tasks

This part of the app opens with all your tasks, of every wiki. For each task you see the first pages, the number of pages and how many are waiting for your review. Below that, if it starts by itself, you see when it runs next, with "Run now" and "Pause". Tasks that come back at set times are at the top, under "Scheduled tasks"; the others, also those set to run once, are under "One-time tasks". If you only have one kind, there are no headings. Click a task to open it. If you have tasks on more than one wiki, you can choose one wiki at the top; the app remembers that.

- **New:** click "New task" and choose what you want to do, such as "Find and replace" or "Improve articles with AI". With "Empty task" you choose the pages and the edits yourself. Every choice makes an ordinary task, in which you can still change everything. The task is named after its first source, such as "Category: Bridges". Click the title to rename it, also while a task runs. A name you typed yourself stays.
- **Ready-made tasks**, below the other choices: correct a spelling mistake, replace a web address or an image, rename a category or a template parameter, and more. You fill in two or three fields, and the app makes the task with its list and its edits. See [Recipes](recipes.md#ready-made-tasks).
- **Import:** takes over a task from somebody else (`.json`), an AutoWikiBrowser settings file (`.xml`) or a text file (`.txt`).
- **Remove:** the task goes to the [trash](start-screen-and-tabs.md#the-trash) for 30 days, with its pages and proposals. What you published with it stays in the log. Only a task that is running cannot be removed: stop it first.
- **Back to the list:** click "All tasks".

Each tab holds one task. A new task or a copy gets its own tab if a task is already open.

Step 2 also has buttons for the whole task: "Save", "Discard changes", "Copy", "Export" and "Remove". "Export" puts the task in your downloads folder as a `.json` file, without the list of pages.

## Calculating proposals

1. Go to "3. Run" or "4. Review".
2. Under "Until this many are ready", choose how many proposals you want in one round. The default is 25, the maximum 1000.
3. Click "Calculate proposals", or press F5.

In step 1 and 2, "Start task" does this right away: it saves your changes, goes to step 4 and calculates the proposals. Nothing is published until you approve it.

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
| You want to improve something else | "Edit" (B), or click a line number to go to that line. It is the same [editor](editing-a-page.md) as for a single page, with all its tools, such as "Ask AI", "Check source" and "Edit one section". |
| You want to see what it will look like | "Preview" (V) |
| You want to know who did what | "History" (H) |
| The page has changed in the meantime | "Recalculate" |

You also see:

- **"Edit summary"**: you can change it for each page. What the tools change is added to it. Pressing Enter in this field approves the proposal.
- **"Minor edit"**: marks the edit as minor.
- **"Ask AI"** beside the text, when you click "Edit". The AI sees your text, what the task changed in it and the warnings. You decide on each edit, and after that you approve the page as usual. See [Asking the AI](editing-a-page.md#asking-the-ai).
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

- "Changed by" keeps only the pages that one rule or part changed, such as "Rule: definately → definitely" or "Spelling list", with the number of pages for each. These are the same names as in [Insight](#insight). It works together with "Show" and the search field.
- With more than eight pages you get a search field. A list shows at most 500 pages.
- Is there no proposal to review, such as with "Skipped"? "Edit" opens the page in the editor in a tab of its own, so you can solve it yourself. The page stays in this list.
- "Start again" is there when no page waits any more: in step 3, and above the list in step 4. It checks the skipped pages and the errors once more. What is approved, published, reverted or rejected stays as it is.
- "Recalculate all" puts all pages that you ticked back in the queue, except what is approved, published or reverted. Useful after you change your rules.
- "Export log" puts a table (`.csv`) with all the pages you handled in your downloads folder.

## Approving identical changes together

With the same replacement on 700 pages, you only have to judge it once. Click "Group identical changes" above the list. The app puts the proposals that remove and add exactly the same text together, the largest group first. Where it is on the page, how often, and the text around it do not matter. For each group you see the number of pages and every change, with the text around it on one page as the example.

| What do you want? | Do this |
|---|---|
| See some of the pages first | "Look at the pages". The list then holds only this group, and you review as usual. "Back to the groups" brings you back. |
| It is right everywhere | "Approve all", and confirm. The button names the number of pages and the account. |
| It is wrong everywhere | "Reject". "Put back" below the list, or Ctrl+Z, undoes that for the whole group. |

- **Never in a group:** pages with a warning, a draft, a change by you, an edit or a remark by the AI, or links to disambiguation pages. You review those one by one. Below the groups you see how many there are.
- A change that only one page has, or one that is too long to show completely, is not in a group either.
- The app saves the pages one by one, just like when you approve them yourself: with the pause between two edits, the emergency stop and a check for edit conflicts. After three errors in a row it stops. You can click "Pause" or "Stop" at any time.
- Just before each page is saved, the app checks whether its proposal is still the one you approved. If not, it stays for you to review.
- In test mode nothing is published.
- With "Changed by" or a search, the groups hold only those pages.

> The same change can be right on one page and wrong on another, for example in a quotation or a name. Look at some pages of a large group first.

## Saving automatically

Once you trust your rules, you don't have to approve every page yourself.

> Review a number of proposals yourself first, for example with [a trial](#a-trial-first). Most wikis only allow automatic edits by approved bot accounts.

1. Go to step 3, "Run", and fill in how many pages you want to go up to.
2. Click "Save automatically". You see which account will be used.
3. Confirm. The app calculates proposals and saves them straight away.

This is how it works:

- The app does not save pages with a warning, a draft or a choice you still have to make. They stay under "To review".
- It does not work with an AI instruction or for links to disambiguation pages. The button is not shown then.
- The pause between two edits and the emergency stop apply here too.
- "Pause" waits before the next page, until you click "Go on".
- "Stop" stops at once, even during the pause.
- After three errors in a row the app stops by itself. It also stops when [others undo the edits](#when-others-undo-the-edits).
- If Wikipedia cannot be reached for a while, the app tries again every minute for half an hour.
- In test mode nothing is published, so you can first see what would happen.

### Switching the computer off afterwards

While it is running, choose under "When this is finished": "Do nothing", "Put the computer to sleep" or "Shut down the computer". At the end you have sixty seconds to cancel. If you stopped it yourself, or something went wrong, the computer stays on. Keep the tab open, otherwise nothing happens.

The computer and the screen stay on while a task is running. You can turn that off in "Settings", under "General". On Linux it depends on your desktop: see [Settings](settings.md#general).

## A trial first

A trial shows how good your rules are before you let the app save the rest.

1. In step 3, click "Trial first", next to "Save automatically".
2. Fill in how many pages you want. The default is 10, the maximum 100.
3. Click "Start trial". The app chooses pages at random from the ones that wait, and calculates proposals until it has that many. The order of your list stays the same. Pages without a change go to "Skipped", as always.
4. Review them in step 4 like any other proposal. In the list they say "Trial.", and "Next page of the trial" takes you to one.

After the last one you see how many were right at once, changed or rejected. A page that you reverted counts as rejected. Then you choose:

- **"Save the rest automatically":** goes on with all other pages, at most 1000, after you confirm.
- **"Look at the edits":** you see this if something was not right. The same mistake can be on the other pages.
- **"Close":** puts the result away. You go on reviewing as before.

A trial is only advice: "Save automatically" also works without one. If you change the edits of the task, the trial no longer counts and you can start a new one. The next round does not start by itself while a trial is on the screen. You can close the app during a trial and go on later.

## When others undo the edits

While a task saves automatically, the app looks whether others undid its edits: at the start, and then every five minutes. It asks about the latest 200 edits of the task from the past thirty days. When three or more were undone, the task stops, because one of your rules may be wrong. Edits that you undid yourself do not count, in the app or on the wiki with one of the accounts in "Settings".

In steps 3 and 4 you then see those edits, with who undid them and why. Look at "View change" and "History", and change the edits in step 2 if necessary. Until you click "I have looked: it may go on", the task saves nothing automatically. After that these edits no longer count; three new ones stop the task again.

If the wiki does not answer, the task goes on and the app looks again later. In test mode it does not look, because nothing is published.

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

This happens on the wiki right away, with your account for edits by hand. In test mode nothing happens. Only administrators can delete and protect, and only with a bot password that includes that right: the login through the browser does not have it.

## Starting a task at a set time

Go to step 3, "Run", and click "Schedule". The app then does the work by itself, for example every night. See [Tasks that start by themselves](scheduled-tasks.md).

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

- **"No page was changed".** All pages were skipped. Tick "Skipped" under "Show" and read the reason. "Start again" checks them once more. Often the text is in a template or footnote: see protected text in [Find and replace](find-and-replace.md).
- **The approve button is grey.** Nothing has changed, or you already approved the page in test mode. The reason is next to the buttons.
- **The page is back in the queue.** Somebody edited it in the meantime. Nothing was saved; have the proposal calculated again.
- **Saving stops after a message on your talk page.** That is the emergency stop. Read the message and click "Read, continue".
