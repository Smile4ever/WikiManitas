# Coming from AutoWikiBrowser

If you know AutoWikiBrowser (AWB), you will soon feel at home here. You can bring your settings with you.

- [Importing your settings](#importing-your-settings)
- [What comes along?](#what-comes-along)
- [Where do I find...?](#where-do-i-find)
- [What works differently?](#what-works-differently)
- [Modules](#modules)
- [Plug-ins](#plug-ins)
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
| settings of the Delinker plug-in | "Links to a site". The app names other plug-ins whose settings it leaves out |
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
| Google search | the source "Google, Bing or DuckDuckGo" |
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

## Modules

Most modules work the way they are. We read 49 modules that people published for AWB, and compared what they use with what the app offers. We did not run them: a module can do anything on your computer, and these were written by others.

| What the module uses | Example | Works here? |
|---|---|---|
| only the text, with ordinary .NET functions | nearly half of what we read | yes |
| common functions of AWB (listed below) | scripts that rename or fill in template parameters | yes, in C# |
| other functions of AWB, such as its general fixes | "Customised General Fixes" | with a line `// reference: C:\AWB\WikiFunctions.dll` at the top, and AWB on your computer |
| files, programs or the internet | modules that read a list from a file | yes, but read carefully what it does |
| a window or message of its own | `MessageBox.Show` | with a line `// reference: System.Windows.Forms.dll`; the window can stop the work |
| the window of AWB (`awb`) | none that we read | no |

These functions of AWB are built in, for C#:

- `Tools`: `GetTemplateParameterValue`, `GetTemplateParametersValues`, `SetTemplateParameterValue`, `UpdateTemplateParameterValue`, `AppendParameterToTemplate`, `RemoveTemplateParameter`, `RemoveTemplateParameters`, `RemoveDuplicateTemplateParameters`, `RenameTemplateParameter`, `GetTemplateArgumentCount`, `GetTemplateName`, `NestedTemplateRegex`, `FirstLetterCaseInsensitive`, `TurnFirstToUpper`, `TurnFirstToLower`, `IsRedirect`, `SplitToSections`
- `Namespace`: `Determine`, `IsMainSpace`, `IsTalk`, `IsUserSpace`. They know the English and Dutch names.
- `Parsers`: `GetTemplate`

They were written again for this app, so in rare cases the result can differ from AWB. Always try a module with "Try out" first. If you do have AWB, the `// reference:` line makes the module use the real ones. The app tells them which wiki the task is for, so names such as `[[Categorie:…]]` are recognised too.

## Plug-ins

The app does not load plug-ins of AWB: they are made for its window. What they do is built in, also for plug-ins that no longer work in AWB itself.

| Plug-in | Here |
|---|---|
| CFD, IFD | "Categories" and "Files" in "2. Edits". You can paste lines from a discussion page, such as `* [[:Category:Old]] to [[:Category:New]]` |
| Delinker | ["Links to a site"](choosing-edits.md#links-to-a-site). An emptied section disappears too |
| TheTemplator | [template actions](choosing-edits.md#templates-and-files), with `%%param:name%%` for the value of another parameter |
| CSVLoader | the source ["Table of your own (CSV)"](making-lists.md#a-table-of-your-own) |
| NoLimits | not needed: a list can have a million pages |
| Bing, Yahoo | the source "Google, Bing or DuckDuckGo" |
| Fronds | save the list of rules as a file and import it, or put the rules on a wiki page and use that as a "Spelling list" |
| TypoScan | the source ["Pages with likely spelling mistakes"](making-lists.md#lists-and-edits). It searches the wiki itself, without the server that TypoScan needed |
| Kingbotk | the template action "Add template if missing", which knows the banner shell of WikiProjects, with `%%class%%` for [the class of the article](choosing-edits.md#the-class-of-an-article) |

## What is missing?

- AWB plug-ins themselves: the app has its own version of what they do.
- Fixes for templates that only the English Wikipedia has, and automatic tags.
- Wikis outside Wikimedia.

The full comparison: [WikiManitas and AutoWikiBrowser compared](compared-with-autowikibrowser.md).
