# WikiManitas and AutoWikiBrowser compared

**What is it for?** Seeing what is the same, what is different, and what only one of the two can do. If you want to switch, read [Coming from AutoWikiBrowser](coming-from-autowikibrowser.md).

> Compiled in December 2026, from the manual of AutoWikiBrowser (AWB) on the English Wikipedia and the source code of its plug-ins. We did not run the two side by side on every point.

- [In short](#in-short)
- [The program](#the-program)
- [Making a list](#making-a-list)
- [Edits](#edits)
- [Reviewing and saving](#reviewing-and-saving)
- [Plug-ins](#plug-ins)
- [Only in AutoWikiBrowser](#only-in-autowikibrowser)
- [Only in WikiManitas](#only-in-wikimanitas)

## In short

| You want | Better suited |
|---|---|
| a program that many editors have used for years | AWB. WikiManitas is young and has mostly been tested with a simulated Wikipedia |
| all general fixes for the English Wikipedia, with automatic tags | AWB |
| a wiki that is not from Wikimedia | AWB |
| macOS, Linux or Android | WikiManitas |
| to stop halfway, keep drafts, and revert a whole task | WikiManitas |
| Wikidata, archive links or AI in your edits | WikiManitas |

## The program

| Subject | AutoWikiBrowser | WikiManitas |
|---|---|---|
| System | Windows. Partly works on Linux with Wine | Windows, macOS, Linux and Android |
| Wikis | Wikimedia wikis and other MediaWiki sites | only Wikimedia wikis, a different one per tab if you like |
| Permission | on the English Wikipedia you ask for access first; the program checks that | the app checks nothing. The rules of your wiki, for example about bots, still apply |
| Working method | one page at a time; with pre-parse mode it first skips the pages without a change | a series of proposals is calculated ahead |
| Settings | one file with settings (`.xml`) | tasks that are kept in the app, with export (`.json`). Reads the files of AWB |
| Stopping halfway | you save the list and settings yourself | list, proposals and drafts are kept |
| Trying out safely | turning off saving yourself | test mode for the whole app |
| Starting from a shortcut | with a settings file and a profile | with a task, which can start calculating |
| Interface | English | 15 languages |

## Making a list

| Subject | AutoWikiBrowser | WikiManitas |
|---|---|---|
| Categories, links, templates, files, search, watchlist, contributions, special pages | yes | yes |
| Google | at most 100 results | Google, Bing or DuckDuckGo, in a window in which you search yourself |
| Database dump | yes, from an unpacked file | yes, without unpacking |
| Web page as a source | yes, also with a regular expression | yes, all links to pages of the wiki |
| Check Wikipedia | yes | yes |
| Wikidata, Quarry, problem list on a wiki page | no | yes |
| Table (CSV) with values per page | with the plug-in CSVLoader | yes |
| Filter, compare, split, talk pages, targets of redirects | yes | yes |

## Edits

| Subject | AutoWikiBrowser | WikiManitas |
|---|---|---|
| Find and replace, with regular expressions | yes (.NET) | yes; the patterns differ slightly |
| Text in templates, footnotes and links | changed too, unless you choose otherwise | protected, unless you choose otherwise |
| Conditions and rules below rules | yes | yes |
| Spelling list (RegExTypoFix) | yes | yes, the same lists |
| General fixes | many, turned on all at once | fewer, chosen [one by one](choosing-edits.md#standard-corrections) |
| Automatic tags such as "orphan" and "stub" | yes | no |
| Categories, files, text at the start or end | yes | yes |
| Changing template parameters | with rules, a module or a plug-in | [template actions](choosing-edits.md#templates-and-files) |
| Links to disambiguation pages | yes | yes, with a suggestion by the AI if you like |
| Dead links | reports `{{Dead link}}` | checks links and adds an archived version, on the default wiki |
| Module in C# or Visual Basic | yes | yes; on macOS and Linux with PowerShell installed. [Which ones work](coming-from-autowikibrowser.md#modules) |
| External program | yes | yes |
| Skipping pages | many conditions, also "the result looks the same" by comparing the HTML | nearly the same conditions. Cosmetic changes are recognised by their kind, not by comparing the HTML |
| AI instruction | no | yes, optional |

## Reviewing and saving

| Subject | AutoWikiBrowser | WikiManitas |
|---|---|---|
| Difference, preview, editing the text | yes | yes |
| Undoing one line | yes | yes, also one change within a line |
| Alerts | yes. Only there: "sic", a stub tag in a long article, unknown parameters in citations | "Check text". Only here: missing files and templates, and a wrong ISBN |
| Saving automatically | for approved bot accounts | with a maximum per run. Pages with a warning wait for you |
| Emergency stop on a message on your talk page | yes | yes |
| Shutting down when finished | yes | yes |
| Move, delete, protect, watch | yes | yes |
| "using AWB" in the summary | yes; can be turned off for bots | no name of the app in the summary |
| Log | can be saved as a file | kept in the app, with export |
| Reverting | by hand on the wiki | one page or a whole task |

## Plug-ins

WikiManitas does not load the plug-ins of AWB. It has its own version of what they do.

| Plug-in | What it does in AWB | In WikiManitas | Difference |
|---|---|---|---|
| CFD, IFD | replaces or removes categories and files after a discussion | "Categories" and "Files" | none that we know of |
| CSVLoader | fills in values from a table | "Table of your own (CSV)" | the values work in every kind of edit |
| Delinker | removes links to a site | "Links to a site" | the settings come along |
| Fronds | loads shared sets of rules | import the file | you fetch the file yourself |
| Kingbotk | puts WikiProject templates on talk pages | "Add template if missing" and `%%class%%` | see below |
| NoLimits | removes the limits on lists, for bots and administrators | a million pages per list | the limits of the wiki itself stay |
| TheTemplator | adds and changes parameters | template actions with `%%param:name%%` | the settings do not come along |
| TypoScan | gets pages with typos from a server that is gone | "Pages with likely spelling mistakes" | searches the wiki itself |
| Bing, Yahoo | search results as a list | "Google, Bing or DuckDuckGo" | you search in a window yourself |

### The class of an article

| | Kingbotk | WikiManitas |
|---|---|---|
| Class "Stub" | on every page of your list, if you turn that on; optionally with `auto=yes` | only if the article has a stub template and at most 500 words |
| Lists and disambiguation pages | you choose the class | recognised |
| Class from other templates on the talk page | no | taken over, if they agree |
| Class in the banner shell | not known: that came later | the new template gets no class of its own, because it inherits that one |
| Start, C and B | you choose for each page, in a window | an estimate by Wikimedia's model that you check, with `%%class:estimate%%` |
| Importance, and parameters per project | separate screens for some projects | you write the parameters yourself. The importance is not determined |

## Only in AutoWikiBrowser

- Wikis outside Wikimedia.
- Fixes for templates of the English Wikipedia, such as merging maintenance templates in `{{Multiple issues}}`, moving templates and sections to their usual place, and cleaning up the banner shell.
- Automatic tags, and categories for people.
- Plug-ins by others for its own window.
- Turning on all general fixes at once.

If you have AWB on your computer, a [module](coming-from-autowikibrowser.md#modules) can still use its general fixes in WikiManitas.

## Only in WikiManitas

- [Reverting](bot-edits.md#reverting) everything a task published, and a [log](log.md) of all your edits.
- [Insight](bot-edits.md#insight): which rules were often right or wrong.
- Data from [Wikidata](wikidata.md) and Quarry in your edits.
- [Dead links](link-maintenance.md) with an archived version.
- An [editor for single pages](editing-a-page.md), [fighting vandalism](fighting-vandalism.md), and writing, translating and assessing articles.
- [AI](using-ai.md), only if you want it.
- A backup every day.
