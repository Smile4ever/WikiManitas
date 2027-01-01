# Troubleshooting

Look for the message you see. Where this chapter has dots, the app shows a name, a number or an explanation.

- [Connecting and logging in](#connecting-and-logging-in)
- [Saving does not work](#saving-does-not-work)
- [Why was a page skipped?](#why-was-a-page-skipped)
- [Warnings with a proposal](#warnings-with-a-proposal)
- [Rules and programs](#rules-and-programs)
- [Links and archive](#links-and-archive)
- [AI](#ai)
- [Reverting](#reverting)
- [Wikidata, Quarry and dumps](#wikidata-quarry-and-dumps)
- [The app itself](#the-app-itself)

## Connecting and logging in

| Message | What does it mean? | What do you do? |
|---|---|---|
| "No connection to Wikipedia. Check your internet connection." | your computer cannot reach Wikipedia | check whether Wikipedia works in your browser. After a short failure the app tries again by itself when it only reads; it never sends an edit twice |
| "Wikipedia is overloaded; try again later" | the servers are busy | wait a few minutes |
| "First log in with your Wikipedia account in Settings, under Accounts." | there is no account yet | log in right there: the app opens the login by itself |
| "That looks like your normal username." or "That is not a bot password" | you entered your normal details. Nothing was sent | log in with the browser, or [make a bot password](getting-started.md#logging-in-with-a-bot-password) |
| "Use a bot password: the username then looks like Name@app." | you entered your normal username | [make a bot password](getting-started.md#logging-in-with-a-bot-password) |
| "Login failed: ..." | Wikipedia refused; the reason follows | check the name and password, or make a new bot password |
| "You are no longer logged in to Wikipedia." | your login has expired | click "Check again" at your account |
| "Your permission has expired or was withdrawn. Log in again." | you withdrew the permission, or it is too old | click "Log in again" |
| "You did not give permission in the browser in time. Try again." | ten minutes went by | start again |
| "Logging in through the browser is not available yet. Use a bot password." | the app has no client ID for this wiki | use a bot password |
| "This account belongs to another wiki. Log in again for this one." | you changed the API address | log in again |
| "Keychain: ..." | your system cannot store a password | on Linux, start a keychain service; unlock it |

## Saving does not work

| Message | What does it mean? | What do you do? |
|---|---|---|
| "Not saved: ..." | Wikipedia refused the edit. The explanation that follows comes from Wikipedia, often in English | if it is about protection or a block, your account is not allowed to do this. If it is about a filter, read which text it stops |
| "Somebody else just edited the article. Try again." | an edit conflict | calculate the proposal again |
| "Stopped: ... wrote on your talk page ..." | the [emergency stop](safety-and-privacy.md#the-emergency-stop) | read the message, solve the problem and click "Read, continue" |
| "Your bot is not approved on ... yet. Confirm it in Settings once it is." | bot edits on another wiki | ask for approval there and tick it under "Publish" |
| "A task is already running." | only one long job can run at a time | wait, or click "Stop" |
| "Wikipedia cannot be reached. Trying again in a minute." | while saving automatically | nothing: the app keeps trying for half an hour |
| "Test mode was changed during the work." | saving automatically stopped because of this | start again |

## Why was a page skipped?

At "Show", tick "Skipped". Every page has a reason.

| Reason | What do you do? |
|---|---|
| "No change needed" | nothing. If you did expect one, read about protected text in [Find and replace](find-and-replace.md) |
| "Skipped ... hits in protected text", "Left ... hits in archive links alone", "Found ... hits with other upper or lower case" | your rule did find something. See [Why did a rule do nothing?](find-and-replace.md#why-did-a-rule-do-nothing) |
| "Only minor or cosmetic changes" | nothing, or untick it under "Skip pages" |
| "Find and replace changed nothing", "The spelling list changed nothing", "Only standard corrections" | you chose to skip these yourself |
| "Only spaces and line breaks would change", "Only capitals would change" | you chose to skip these yourself |
| "Page does not exist" | check the title, or choose "Create them too" |
| "This page already exists" | you chose to only create pages |
| "Redirect", "Disambiguation page" | use "Replace redirects by their targets", or untick the option to skip them |
| "Contains {{nobots}} or {{in use}}" | the page has one of these templates. Leave it alone |
| "Contains the template ..." | it is in your list of templates to skip |
| "Edited only recently by ..." | try again later |
| "Does not contain the required text", "Contains excluded text" | your conditions under "Skip pages" |
| "Shorter than the minimum", "Longer than the maximum" | the same |
| "Contains no links", "Check text finds no mistakes" | the same |

## Warnings with a proposal

A page with a warning is never saved automatically.

| Warning | What do you do? |
|---|---|
| "Opening and closing brackets of ... are no longer balanced." | a `{{`, `}}`, `[[` or `]]` is missing. Click "Check text" and correct it, or reject |
| "A footnote has disappeared." | was that the intention? If not, reject and change your rule |
| "Internal links disappeared." | the same |
| "An existing footnote disappeared or changed." | an edit by the AI touched a source. Compare carefully |
| "The page becomes more than 20% shorter." | your rule probably removes too much |
| "The page would become empty." | reject and check your rules |
| "An AI edit did not fit exactly and was left out: ..." | the rest of the proposal may still be right |

## Rules and programs

| Message | What do you do? |
|---|---|
| "Rule '...' is not a valid regular expression: ..." | check the brackets and `\`: see [Find and replace](find-and-replace.md) |
| "Rule '...' is too heavy for this page" | make the pattern more precise, with `[^\n]*` instead of `.*` |
| "Sub-rules can be at most ten levels deep." | split the rule |
| "The program cannot be started: ..." | check the path. If the program is not in your PATH, give the full path |
| "The program did not finish within 60 seconds." | the program hangs or is too slow |
| "The program gave an error: ..." | the last line of its error output follows |
| "The program gave back no text." | make sure the script always returns the text, even if nothing changes |
| "The title holds a character that this program could run as a command: ..." | start the script directly, without `cmd` or `powershell -Command` |
| "The module gave an error: ..." | try it in "Try out rules"; you see the line number |

## Links and archive

| Message | What does it mean, and what can you do? |
|---|---|
| "Dead, without an archived version: ..." | look for another source yourself |
| "Redirects to a general or error page; check whether the source is really gone: ..." | open the link and the archived version |
| "The certificate of this site is not valid; check whether the source is really gone: ..." | a browser warns visitors of this site. Open the link and the archived version |
| "The domain is for sale. Look for an archived version from before that yourself: ..." | take a version from around the access date |
| "Marked as dead, but it responds. ..." | open the link and choose a button. "It works: remove the mark" takes the mark away. "It does not work: find an archived version" looks for one from the time of the mark. Both make a proposal that you review first |
| "This site does not respond; check whether the source is really gone: ..." | this may be temporary. Open the link and the archived version, and reject the proposal if the link works |
| "Not responding, and there is no archived version: ..." | this may be temporary. Try again later, or look for another source |
| "Not responding, not changed: ..." | an older version of the app said this. Click "Start again" to look for an archived version |
| "No links to check on this page." | nothing. The page has no external links, or only links that already have an archived version |
| "5 links checked, no dead links found." | nothing: every link that was checked works |
| "Not checked, because the site refused or had an error: ..." | open the link yourself. Some sites do not let apps in, while the page is there |
| "The Internet Archive did not respond. Try this link again later: ..." | this is temporary |
| "Only the first 60 of ... links were checked." | publish first, then do the page once more |

## AI

| Message | What do you do? |
|---|---|
| "Claude Code was not found..." or "Codex was not found. Install it, or enter the path in Settings.", or the same for GitHub Copilot | see [Using AI](using-ai.md#choosing-a-route) |
| "Claude Code is not logged in. Run 'claude auth login' in a terminal.", or the same for Codex with 'codex login' and GitHub Copilot with 'copilot login' | do that, and click "Check again" |
| "ANTHROPIC_API_KEY is set in your environment. Claude Code then uses that key instead of your subscription." | remove that environment variable if you don't want this |
| "The Claude Code limit has been reached. ..." | wait, or let the API take over |
| "The Codex limit has been reached. ..." or "The GitHub Copilot limit has been reached. ..." | wait, or choose another route |
| you did log in with `copilot login`, but the app says that GitHub Copilot is not logged in | Copilot then kept your login in a file, because your system has no keychain. The app does not use that file. Install a keychain such as GNOME Keyring, and log in again |
| "The company that runs this model for OpenRouter is busy or has a problem. ..." | with a free model from the list, the app already tried the other free ones. Try again later, or choose another model |
| "First enter your Anthropic API key in Settings.", or the same for OpenAI | enter it, or choose the other route |
| "Enter the price per million tokens in Settings; without a price the cost limit cannot work." | enter both prices, or set the limit to 0 |
| "Your limit per round has been reached (...)." | start a new round, or raise the limit |
| "The AI service is overloaded; try again later" | wait a while |
| "The page is too long for the AI instruction." | edit it by hand or with rules |
| "The AI refused this instruction" | word it differently |

## Reverting

| Message | What does it mean, and what can you do? |
|---|---|
| "Turn off test mode first to revert an edit." | reverting is an edit too |
| "Later edits make automatic reverting impossible. Do it on Wikipedia itself." | open the page and use "History", with "Undo this edit" |
| "This edit had already been reverted." | there is nothing to do |

## Wikidata, Quarry and dumps

| Message | What do you do? |
|---|---|
| "The Wikidata query service cannot be reached." | wait. If it stays this way, check the address under "Advanced" |
| "Wikidata does not understand this query. Check the SPARQL." | correct your conditions |
| "Quarry has no result for this query. Run it there first." | click "Submit Query" on Quarry |
| "PetScan could not run this query. ..." | open the query on PetScan and see whether it gives pages there |
| "PagePile has no list with the number ..." | check the number, or make the list again |
| "This list is for ..., and this task works on ..." | open a tab for that wiki, or make a list for this one |
| "This result has more than 200000 rows. Add a LIMIT to the query." | limit the query |
| "No pages found. Use a 'pages-articles' file (.xml or .xml.bz2)." | you chose a different kind of dump |
| "The dump is damaged or incomplete: ..." | download the file again |

## The app itself

**The app does not start or shows an empty window.** On Windows, WebView2 may be missing; on Linux, WebKitGTK 4.1.

**"This database was made by a newer version of WikiManitas. Install that version again."** You installed an older version over a newer one. Get the newest.

**"The file with your tasks and drafts was damaged."** The app put back the last good backup itself. The damaged file is kept; the message says where. Check whether your latest work is still there.

**"The daily backup failed: ..."** Often the disk is full. Make room, or save a backup elsewhere yourself.

**"Another program is using the database, for example a second window of WikiManitas. Close it and try again."** It can also be a virus scanner or a synchronisation program.

**A message is in English although you use another language.** It has not been translated yet. Look for it in the lists above, or report it on GitHub.

**Is your problem not listed?** Click "Report a problem" next to the message, or in "Settings" under "About WikiManitas". GitHub opens in your browser with the message and the version filled in. Say what you did and what went wrong, and send it; you need an account on GitHub. The report is public: check whether you want to share the page titles in it, and leave out passwords and keys. After an internal error of the app, "Settings" shows it above the button; it goes along with the report, so read it first and take out what others may not see. Do not report a security problem in public, but through the Security tab.
