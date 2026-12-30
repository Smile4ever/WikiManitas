# Getting started

In this chapter you install WikiManitas, log in and make your first edit.

- [Installing](#installing)
- [Starting for the first time](#starting-for-the-first-time)
- [Logging in with a bot password](#logging-in-with-a-bot-password)
- [Logging in with the browser](#logging-in-with-the-browser)
- [Test mode or publishing](#test-mode-or-publishing)
- [Your first edit](#your-first-edit)
- [Your first bot edit](#your-first-bot-edit)
- [New versions](#new-versions)
- [What can go wrong?](#what-can-go-wrong)

## Installing

Get the newest version from <https://github.com/Smile4ever/WikiManitas/releases>.

| System | File | Good to know |
|---|---|---|
| Windows 10 and 11 | `.exe` | The app uses WebView2 for its window. It is normally on your computer already. |
| macOS | `.dmg` | |
| Linux | `.deb`, `.rpm` or `.AppImage` | You need WebKitGTK 4.1. On Debian and Ubuntu it comes with the `.deb`. |
| Android 7 or newer | `.apk` | Allow your browser or file manager to install apps. [What is different on Android](android.md). |

The files are not signed, so your system asks for confirmation the first time:

- **Windows** shows a SmartScreen window. Choose "More info" and then "Run anyway".
- **macOS** blocks the app at first. Allow it in the system settings, under Privacy & Security.

To make sure that your download is intact, compare it with the file `SHA256SUMS` on the same page.

## Starting for the first time

The first time, the app takes you through four steps.

1. **"Choose your language".** The app suggests the language of your system. Click a language and then "Next".
2. **"Log in to Wikipedia".** See below for how this works. If you want to look around first, choose "Continue without account". You can then try everything, but publish nothing.
3. **"Do you want to use AI?"** You don't have to: everything else works without AI. If you do want it, read [Using AI](using-ai.md).
4. **"Try first or publish right away?"** Choose "Test mode" and click "Get started".

You can go through these steps again later: open "Settings", then "About WikiManitas", and click "Show the welcome screens again".

## Logging in with a bot password

A bot password is a separate password that Wikipedia makes for one program. You don't need a bot to have one. You never give the app your normal password, and you can withdraw a bot password without changing your normal one.

1. Click "Create a bot password on Wikipedia". Special:BotPasswords opens in your browser.
2. Log in there and give the bot password a name, such as `wikimanitas`.
3. Tick the permissions. You need at least those to edit pages and to create pages. To use your watchlist and notifications in the app, also allow it to view and edit your watchlist, patrol changes and read your notifications.
4. Wikipedia shows you, only once, a username such as `Name@wikimanitas` and a long password. Copy them to "Username" and "App password (bot password)".
5. Click "Log in". If it works, your account shows "Logged in".

Use the full username, including the `@` and what follows it. Without that part the app refuses, with "Use a bot password: the username then looks like Name@app."

Your password goes into the keychain of your system, not into a file of the app.

## Logging in with the browser

If you see the button "Log in with the browser", you don't need a bot password.

1. Click the button. Wikipedia opens in your browser.
2. Log in there if you haven't already, and give permission.
3. Return to the app. You have ten minutes.

The app never sees your password. To use a different account, first log in to that account in your browser. Choose "Use a bot password" if you would rather have one.

The button comes for Wikipedia and its sister projects as soon as Wikimedia has approved WikiManitas. Until then, use a bot password. For another wiki you need a client ID of that wiki. See [Settings, Advanced](settings.md#advanced). You can withdraw your permission on Wikipedia, at Special:OAuthManageMyGrants.

## Test mode or publishing

In **test mode** everything works, but nothing is published. Buttons then have a different name, such as "Approve (test)" or "Save (test)". This way you can safely learn what the app does.

The switch "Test mode" in the top right corner always shows where you are. When it is off, it has a yellow background, and what you approve is published. Switching it off asks you to confirm with "Start publishing"; switching it on works right away.

Good to know:

- What you approved in test mode is not published by itself later. You approve it again.
- You cannot revert in test mode.
- IABot does not work in test mode, because it does not take test mode into account.
- One thing is public even in test mode: if you ask the AI for an archive link and there is no copy yet, it can have the page saved at the Internet Archive.

## Your first edit

Pick a small improvement, such as a typo. Do it in test mode first.

1. On the start screen, type the first letters of a title at "Edit a single page". The app suggests titles. Choose one and click "Open page".
2. The wikitext appears. Correct the mistake.
3. Click "Difference". On the left you see what was there, on the right what it becomes.
4. Look at the "Edit summary" at the bottom. The app suggests one. Change it if you like.
5. Click "Save (test)". Nothing happens on Wikipedia.

Ready for the real thing?

1. Click "Test mode" in the top right corner, then "Start publishing".
2. Open the page, check the difference once more and click "Publish".
3. Click "View change" to see the edit on Wikipedia.

Made a mistake after all? Click "Revert" and then "Yes, revert on Wikipedia". You can also do that later from the [Log](log.md).

## Your first bot edit

"Bot" sounds grand, but it is simply the same edit on several pages, which you approve one by one. Do this in test mode first too.

The example corrects a spelling mistake: `definately` should be `definitely`. On a wiki in another language, choose a common mistake in that language.

1. On the start screen, choose "Bot edits" and click "New task".
2. In "1. List", choose "Search" as the "Source" and type a mistake between quotation marks, such as `insource:"definately"`. Set "At most" to 10 and click "Get".
3. Click "Choose edits". Under "Find and replace", click "Add rule". Enter `definately` at "Find" and `definitely` at "Replace with". Click "Save".
4. Click "Start task". You go to "3. Review", where the proposals appear.
5. Look at each difference. Click "Approve (test)" or "Reject".

Read more in [Bot edits](bot-edits.md).

## New versions

Once a day the app looks on GitHub for a newer version, and downloads it in the background. The start screen says when it is ready. It is installed when you close the app; with "Restart now" that happens right away. Your tasks and drafts stay.

- The app only installs a version that is signed with the key of the project. That way nobody can slip in another program.
- It does not install while another window of WikiManitas is open, or while the computer shuts down. It tries again the next time.
- This works on Windows, on macOS and with the AppImage for Linux. With a `.deb` or `.rpm` package and on Android, the app only tells you about the new version: use "View it on GitHub" and install it the same way as the first time.

You can turn both parts off in "Settings", under "About WikiManitas". If you only turn off the installing, you get the button "Install now" instead. There you can also look right away with "Check now".

## What can go wrong?

- **"Login failed".** Check the username, including the part after `@`. If in doubt, make a new bot password.
- **The app says that it cannot use a keychain.** The message starts with "Keychain:". On Linux a keychain service must be running, such as GNOME Keyring or KWallet.
- For other messages, see [Troubleshooting](troubleshooting.md).
