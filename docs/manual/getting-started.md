# Getting started

In this chapter you install WikiManitas, log in and make your first edit.

- [Installing](#installing)
- [Starting for the first time](#starting-for-the-first-time)
- [Logging in with the browser](#logging-in-with-the-browser)
- [Logging in with a bot password](#logging-in-with-a-bot-password)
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

The first time, the app takes you through three or four steps.

1. **"Choose your language".** The app suggests the language of your system. Click a language and then "Next".
2. **"Look around first, or log in?"** With "Look around first" you can try everything in test mode, and nothing is published. The app asks you to log in when you first want to publish. With "Log in now" you do that right away; see below for how this works.
3. **"Do you want to use AI?"** You don't have to: everything else works without AI. If you do want it, GitHub Copilot is chosen already, which also works with its free plan. OpenRouter is free to start too, and you do not have to install anything for it. [More about it](using-ai.md#choosing-a-route).
4. **"Try first or publish right away?"** You only see this when you are logged in. Choose "Test mode" and click "Get started".

You can go through these steps again later: open "Settings", then "About WikiManitas", and click "Show the welcome screens again".

## Logging in with the browser

This is the easiest way, on Wikipedia and its sister projects.

1. Click "Log in with the browser". Wikipedia opens in your browser.
2. Log in there if you haven't already, and give permission.
3. Return to the app. You have ten minutes.

The app never sees your password. To use a different account, first log in to that account in your browser.

With this login the app can edit, create and rename pages, also protected ones, patrol, roll back, and read and change your watchlist and notifications, as far as your account may do that. It cannot delete or protect pages.

For another wiki you need a client ID of that wiki. See [Settings, Advanced](settings.md#advanced). Without one, use a bot password. You can withdraw your permission on Wikipedia, at Special:OAuthManageMyGrants.

## Logging in with a bot password

Would you rather not log in with the browser, or are you an administrator who wants to delete or protect pages in the app? Then use a bot password: a separate password that Wikipedia makes for one program. You don't need a bot to have one. You never give the app your normal password, and you can withdraw a bot password without changing your normal one.

Click "Use a bot password". The app shows these steps, with the names as they are on Wikipedia:

1. Click "Open the page on Wikipedia". Special:BotPasswords opens in your browser, with the name `WikiManitas` filled in. If Wikipedia asks for your normal password there, that is right.
2. Tick the permissions. You need the first two; tick the others for what you want to use:

   | On Wikipedia | What the app does with it |
   |---|---|
   | Edit existing pages | edit pages |
   | Create, edit, and move pages | create and rename pages |
   | View your watchlist, Edit your watchlist | show and change your watchlist |
   | Read my notifications | show your notifications |
   | Edit protected pages | edit protected pages that your account may edit |
   | Patrol changes to pages | mark changes as patrolled |
   | Rollback changes to pages | revert vandalism in one go |
   | High-volume (bot) access | many edits with a bot account |

3. Click "Create" at the bottom. Is there no such button? Then you made this password before: tick "Reset the password" and click "Update".
4. Wikipedia shows you, only once, a username such as `Name@WikiManitas` and a long password. Copy all the text, and paste it in the field "Username" or "App password (bot password)". The app fills in both.
5. Click "Log in". If it works, your account shows "Logged in".

Did you enter your normal username or password? The app notices that, sends nothing and says what it needs.

If something is missing, your account shows "Not allowed yet". [What to do then](start-screen-and-tabs.md#what-a-login-may-not-do-yet).

Your password goes into the keychain of your system, not into a file of the app.

## Test mode or publishing

In **test mode** everything works, but nothing is published. Buttons then have a different name, such as "Approve (test)" or "Save (test)". This way you can safely learn what the app does.

The switch "Test mode" in the top right corner always shows where you are. When it is off, it has a yellow background, and what you approve is published. Switching it off asks you to confirm with "Start publishing"; switching it on works right away.

Good to know:

- What you approved in test mode is not published by itself later. You approve it again.
- You cannot revert in test mode.
- IABot does not work in test mode, because it does not take test mode into account.
- One thing is public even in test mode: if you ask the AI for an archive link and there is no copy yet, it can have the page saved at the Internet Archive.

### Logging in later

If you switch off test mode without an account, the app asks you to log in right there, over the screen you are in. The same happens with other things that need an account. Your text and everything else stays as it was. After logging in, test mode goes off; otherwise, click the button again. With "Not now" nothing changes.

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

1. On the start screen, choose "Tasks", and click "New task" and "Empty task".
2. In "1. List", choose "Search" as the "Source" and type a mistake between quotation marks, such as `insource:"definately"`. Set "At most" to 10 and click "Get".
3. Click "Choose edits". Under "Find and replace", click "Add rule". Enter `definately` at "Find" and `definitely` at "Replace with". Click "Save".
4. Click "Start task". You go to "3. Review", where the proposals appear.
5. Look at each difference. Click "Approve (test)" or "Reject".

Read more in [Tasks](tasks.md).

## New versions

Once a day the app looks on GitHub for a newer version, and downloads it in the background. The start screen says when it is ready. It is installed when you close the app; with "Restart now" that happens right away. Your tasks and drafts stay.

The first time that a newer version runs, the start screen says so, with the main changes in a few sentences. "Details" opens a list of everything that changed since the version you used before; × takes the message away. You always find that list again in "Settings", under "About WikiManitas", at "What is new?", or with "Search" (Ctrl+P). The list itself is only in English.

- The app only installs a version that is signed with the key of the project. That way nobody can slip in another program.
- It does not install while another window of WikiManitas is open, or while the computer shuts down. It tries again the next time.
- This works on Windows, on macOS and with the AppImage for Linux. With a `.deb` or `.rpm` package and on Android, the app only tells you about the new version: use "View it on GitHub" and install it the same way as the first time.

You can turn both parts off in "Settings", under "About WikiManitas". If you only turn off the installing, you get the button "Install now" instead. There you can also look right away with "Check now".

## What can go wrong?

- **"Login failed".** Check the username, including the part after `@`. If in doubt, make a new bot password.
- **The app says that it cannot use a keychain.** The message starts with "Keychain:". On Linux a keychain service must be running, such as GNOME Keyring or KWallet.
- For other messages, see [Troubleshooting](troubleshooting.md).
