# Coming from AutoWikiBrowser

If you know AutoWikiBrowser (AWB), you will soon feel at home here. You can bring your settings with you.

- [Importing your settings](#importing-your-settings)
- [What comes along?](#what-comes-along)
- [Where do I find...?](#where-do-i-find)
- [What works differently?](#what-works-differently)
- [What is missing?](#what-is-missing)

## Importing your settings

1. In AWB, save your settings as a file (`.xml`).
2. Open "Bot edits" and click "Import". The app makes a new task. You can also import into an existing task: click "Import rules or task" in step 2.
3. Read the messages below the rules. They tell you what came along and what to watch out for.
4. Click "Save".
5. Try the rules on a few pages, under "Try out rules".
6. Work in test mode at first.

In an existing task, whatever you had already filled in stays.

You can import a text file with titles in the same way, from the list of tasks.

## What comes along?

| In AWB | Here |
|---|---|
| normal rules (Find and replace) | rules under "Find and replace" |
| advanced rules, with conditions and rules below them | a group: a rule without search text, with the others as sub-rules |
| rules for templates | "Only within template (* is any)" |
| substituting templates | "Substitute template" |
| General fixes | the [standard corrections](choosing-edits.md#standard-corrections) that work on every wiki |
| adding, replacing and removing categories | "Categories and fixed text" |
| replacing or removing files, or putting them in a comment | "Templates and files" |
| prepending or appending text | "Text at the start" and "Text at the end" |
| skip conditions | "Skip pages" |
| edit summary | the edit summary, followed by `%%actions%%` |
| list of pages | the list in step 1 |
| module (C# or Visual Basic) | comes along, but stays **off** until you turn it on yourself |
| external program | does **not** come along. Fill it in yourself under "Program" |

The last two are there for your safety. A file from somebody else should not be able to start a program on your computer just like that. Read a module before you turn it on.

## Where do I find...?

| AWB | WikiManitas |
|---|---|
| Make list | "1. List" |
| List comparer | "Compare with another task", or "What to do with the results?" |
| Start | "Calculate proposals" (F5) |
| Save | "Approve and publish" (G or Ctrl+Enter) |
| Skip | "Reject" (A) |
| Bot, auto save | "Save automatically" |
| RegExTypoFix | "Spelling list" |
| Alerts | "Check text" |
| Regex tester | "Try out rules" |
| Database scanner | the source "Database dump" |
| External processing | "Program" |
| Custom module | "Module for AutoWikiBrowser (C# or Visual Basic)" |
| Logs | "Export log" and the "Log" part of the app |
| Disambiguation | "Resolve links to disambiguation pages" |

## What works differently?

- **Text in templates, footnotes and link targets is protected by default.** AWB often did change it. If you want that here too, untick the box below the rules.
- **You review ahead.** The app calculates a series of proposals while you are already looking at the first one. There is no waiting for each page.
- **Everything is kept.** You can stop halfway and carry on next week.
- **`$1`, `${name}` and the keywords** `%%title%%`, `%%pagename%%`, `%%fullpagename%%`, `%%namespace%%`, `%%key%%` and most others work as you are used to. In categories too: `Bridges|%%key%%`.
- **Regular expressions** are very similar to those of .NET, but not quite the same. A pattern that does not work here gives an error message. In a spelling list, such patterns are skipped and counted.
- **Saving automatically** can't be combined with an AI instruction.
- **Pages with only minor or cosmetic changes** are skipped by default.

## What is missing?

- AWB plug-ins.
- Fixes for templates that only the English Wikipedia has.
- Searching with Google.

The full comparison is in [features.md](../features.md#compared-with-autowikibrowser).
