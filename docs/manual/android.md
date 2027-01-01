# WikiManitas on Android

The Android app is the same as the one for the computer, with the same parts. It is new and has been tested less: start in test mode.

## Installing

1. Download the `.apk` file from <https://github.com/Smile4ever/WikiManitas/releases> on your phone or tablet.
2. Open it. Android asks whether your browser or file manager may install apps. Allow it.
3. Install a new version the same way, over the old one. Your tasks and drafts stay.

## What is different?

| Part | On Android |
|---|---|
| AI | only through OpenRouter, or with your own API key from Anthropic or OpenAI. Claude Code, Codex, GitHub Copilot and Ollama do not exist for Android |
| Programs and modules in a task | do not work |
| Database dump | not available: those files are too large |
| IABot and Quarry | open in your browser. For a new query, the SQL is on your clipboard: paste it into Quarry |
| Tasks that start by themselves | not available: Android stops an app that is not in view |
| Backups | every day, as on the computer. You cannot save a copy elsewhere or read one from a file |
| Exporting a task, a list or the log of a task | not possible: Android hides the folder in which an app may put files |
| Shutting down the computer after saving automatically | does not exist |

Keep the app in view while a long task is running. Android can stop an app in the background. What was already saved stays in the [log](log.md).

## Logging in

After you log in with the browser or connect to OpenRouter, the browser goes back to the app by itself. Some browsers first ask whether they may open the app, or do nothing: tap "Back to WikiManitas" on the page. The tab in your browser stays open; you can close it.

## The back button

The back button or gesture of Android first closes what is open over the screen, such as a menu or "Points to improve". After that it goes to the tab, page or step where you were before, and in the end to the start screen. From there it leaves the app. Your tabs and drafts stay.

## Rows that you can swipe

Where a row of buttons ends at the edge of the screen, swipe it sideways to see the rest. This goes for the tabs, the tools and buttons with a text, and the sections of "Settings".

## Where is your data?

Tasks, drafts and passwords are in the app's protected storage. Passwords are also encrypted with a key that never leaves your device. If you remove the app, everything is gone. No copy goes to Android's cloud backup.
