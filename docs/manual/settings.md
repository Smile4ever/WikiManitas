# Settings

Open them with the button at the top right, or find one with Ctrl+P. Choose a group on the left. "Save" saves all groups at once. As long as you see "Not saved yet.", you can go back with "Discard". Test mode, your accounts and the position of the tabs take effect immediately.

- [General](#general)
- [Accounts](#accounts)
- [Publish](#publish)
- [Outdated sentences](#outdated-sentences)
- [AI](#ai)
- [Storage](#storage)
- [Shortcuts](#shortcuts)
- [Extensions](#extensions)
- [Advanced](#advanced)
- [About WikiManitas](#about-wikimanitas)

## General

| Setting | Explanation | Default |
|---|---|---|
| "Default wiki" | the wiki on which every new tab starts | en.wikipedia.org |
| "App language" | twenty languages, or "System language" | system |
| "Single letters as shortcuts" | such as G to approve and A to reject. Turn this off if you hit keys by accident. You can also [choose other keys](shortcuts.md#your-own-shortcuts) | on |
| "Colours in wikitext" | colour for templates, links and footnotes | on |
| "Show the tabs in a column at the side" | | off |
| "Open WikiManitas when I log in to my computer" | handy with the [daily look for software versions](wikidata.md#new-software-versions). It is a setting of your system, so you can also switch it off there | off |
| "Customize toolbar" | choose the buttons in the bar at the top; see [Customize the bar](start-screen-and-tabs.md#customize-the-bar) | |
| "Show a notification when a task has finished" | from your system, with the result. Only when you are in another program, and for jobs of more than five seconds that you did not stop yourself. For a scheduled task it always comes. Also turns the notification of a [reminder](start-screen-and-tabs.md#reminders) on or off | on |
| "Play a sound when a task has finished" | only for jobs of more than five seconds that you did not stop yourself | off |
| "Keep the computer and the screen on while a task runs" | not on Android. During a pause the computer may go to sleep. A laptop still sleeps when you close it, if your system is set that way. On Linux it works through systemd or GNOME: on some desktops the screen can still go off, and putting the computer to sleep yourself can be refused while a task runs | on |

## Accounts

See [Accounts](start-screen-and-tabs.md#accounts).

## Publish

| Setting | Explanation | Default |
|---|---|---|
| "Test mode: do not publish approved proposals" | the same as the button at the top right | on |
| "Mark edits as bot edits" | only if your bot approval covers this kind of edit | off |
| "Minimum number of seconds between two edits" | 0 to 300 | 5 |
| "Watchlist" | whether pages you edit are added to your watchlist | "As in my preferences on Wikipedia" |
| "Name WikiManitas in the edit summary" | ends the summary of each edit with "via WikiManitas", so that others can see what you used. Also on Wikidata, and in the reason when you move, delete or protect a page. Not in replies and new topics on talk pages, where the wiki writes the summary, and not if there is no room left | on |
| "Stop saving when there is a new message on my talk page" | the [emergency stop](safety-and-privacy.md#the-emergency-stop) | on |

If you added other wikis, they are listed here too. For each wiki, tick "My bot is approved here" if that is the case. "Remove" takes the wiki off your list.

### Edit summaries in your language

The app writes short summaries itself, such as "removed duplicate category". It has them in 50 languages. For any other language, or to improve them:

1. At "Edit summaries", choose the wiki and open "Change the summaries".
2. Write your own text next to the English one, or click "Let the AI translate them". What you wrote yourself stays.
3. Read the translations. The AI leaves out what it does not know, but it can be wrong in a small language.
4. Click "Save the summaries". They count for every wiki in that language.

Keep the marks between braces, such as `{0}`: the app puts a title, a number or a name there. An empty field uses the grey text.

## Outdated sentences

| Setting | Explanation | Default |
|---|---|---|
| "Categories, one per line" | where the app searches | Computing, Transport |
| "Subcategory levels" | 0 to 5 | 2 |
| "Maximum number of articles" | 1 to 50,000, divided over the categories | 1000 |
| "Signal words, one per line" | words that suggest an outdated sentence | ten English words and phrases, or eleven Dutch ones if the Dutch Wikipedia is your default wiki |

These are for your default wiki. Every other wiki has its own: open *Outdated sentences* there and click "Change". The maximum number of articles is the same for all wikis.

## AI

See [Using AI](using-ai.md) for the route, the model and the limits. "No AI: hide everything that uses it" [turns AI off completely](using-ai.md#working-without-ai). You also find here:

| Setting | Explanation | Default |
|---|---|---|
| "Sentences per round" | for outdated sentences, 1 to 100 | 10 |
| "Searches per sentence" | how often the AI may search the web, 0 to 10. With 0, the AI does not read web pages in a conversation either | 3 |
| "For outdated sentences, learn from what I rejected or edited" | | on |
| "Agreements with the AI" | what the AI must keep to, for each wiki; see [Using AI](using-ai.md#agreements-for-each-wiki) | none |

## Storage

Here you see how large the database is.

- **"Delete old texts"** removes the full text of pages you finished more than 30 days ago. The log and reverting keep working; you just no longer see the difference in the app.
- **"Open the trash"** shows what you deleted in the last 30 days. See [The trash](start-screen-and-tabs.md#the-trash).
- **Backups:** see [Backups](safety-and-privacy.md#backups).

## Shortcuts

Here you choose other keys for what the app does, or switch a shortcut off. A change counts at once, in every window. See [Your own shortcuts](shortcuts.md#your-own-shortcuts). Not on Android.

## Extensions

An extension is a small program by somebody else that adds buttons and checks to the editor, or works in previews. Not on Android.

1. Click "Install from a file" and choose a `.zip` or `.xpi`, made for WikiManitas or one of the [extensions for Firefox](#extensions-for-firefox) that work here, or a [user script](#user-scripts) (`.user.js`).
2. Read what it may do: the first sentence says whether it can send the text of a page somewhere, and the rest is under "What else it may do". Click "Install and allow". WikiManitas does not check who made it, so only do this if you trust that person.
3. In the editor there is now a button "Extensions". What an extension proposes comes in your text; look at the difference before you publish. Its checks are in "Check text".

An extension cannot publish, log in or open your files. One made for WikiManitas has no internet either; an [extension for Firefox](#extensions-for-firefox) or user script only reaches the websites that you see before you install it. It can still propose something that looks right and is wrong.

Under *Extensions* you also switch one off, see what it wrote the last time, or remove it. If it fails three times in a row, the app switches it off. One that you installed from a file and that is not in the catalog, you update by installing the newer file; what it remembered stays.

### Extensions for Firefox

These work in every preview in WikiManitas, and [elsewhere if you allow it](#where-an-extension-works):

| Extension | What it does here |
|---|---|
| [Middle Click On Page Closes Tab](https://addons.mozilla.org/firefox/addon/middle-click-on-page-close-tab/) | a click with the middle button next to a link closes the tab |
| [Double Click On Page Closes Tab](https://addons.mozilla.org/firefox/addon/double-click-on-page-close-tab/) | a double click closes the tab |
| [Delete Tab](https://addons.mozilla.org/firefox/addon/delete-tab/) | Delete closes the tab, after you clicked in the preview |
| [Multi Links Plus](https://addons.mozilla.org/firefox/addon/multi-links-plus/) | drag a box around links with the right button to open or copy all of them |
| [ScrollKey](https://addons.mozilla.org/firefox/addon/scrollkey/) | J and K scroll the page, G goes to the end and GG to the beginning, after you clicked in the preview |
| [Translate Now](https://addons.mozilla.org/firefox/addon/translate-now/) | opens a translation of the page or of the selected text in your browser |
| [Swift Bookmarks for Diigo](https://addons.mozilla.org/firefox/addon/swift-bookmarks-for-diigo/) | saves the page to Diigo, and shows your Diigo library in a tab |
| [Tab Center Reborn](https://addons.mozilla.org/firefox/addon/tabcenter-reborn/) | shows the tabs of WikiManitas below each other in a panel beside the page |
| [Who Wrote That?](https://addons.mozilla.org/firefox/addon/whowrotethat/) | shows who wrote which part of an article: click "Who Wrote That?" above the text, then a piece of text |
| [Wikipedia Peek](https://addons.mozilla.org/firefox/addon/wikipedia-peek/) | shows the beginning of an article, with a picture, when you point at a link |
| [Entity Explosion](https://addons.mozilla.org/firefox/addon/entity-explosion/) | shows what Wikidata knows about the page, with links to other websites about it |
| [Wikimedia Commons Search](https://addons.mozilla.org/firefox/addon/wikimedia-commons-search/) | looks for pictures about the selected text |
| [Resurrect Pages](https://addons.mozilla.org/firefox/addon/resurrect-pages/) | opens an archived version of a page or a dead link |
| [Reverse Image Search](https://addons.mozilla.org/firefox/addon/image-reverse-search/) | looks for other places with the same picture: right-click on it |

They are in *Catalog*, the page after *Extensions*. Click "Install", read what the extension may do, and click "Install and allow". The app gets the names, pictures and files from addons.mozilla.org and greasyfork.org when you open the settings, so that the catalog is ready sooner. When there is a newer version, the button says "Update".

Many other extensions can work too, if they need nothing that only a browser has, such as history: save the `.xpi` file and use "Install from a file". The app says so when it asks for more.

- "Tab" is a tab of WikiManitas. Pages of the wiki open in a tab here, and other links in your browser. "New window" is always your browser.
- A tab that you closed by accident comes back with Ctrl+Shift+T.
- An extension with a button has it at the top of the app, next to "Shortcuts". You can [move or remove it](start-screen-and-tabs.md#customize-the-bar). A click opens its popup or does something with the page.
- To switch an extension off, right-click its button and choose "Switch off". In "Settings", under "Extensions", you can do that for every extension, also one without a button: untick "In use". There you switch it on again too. It keeps what it remembered.
- What an extension adds to the menu, you find with a right-click in the preview, on a tab or on its button. Shift + right-click gives the ordinary menu.
- Its own options are under the button "Settings" next to the extension.
- A panel beside the page opens and closes with the button of the extension. Drag its edge to change the width. In a narrow window there is no panel.
- When the panel is a list of your tabs, WikiManitas hides its own tabs, at the top or at the side. They come back when you close the panel, switch the extension off or make the window narrow. "Search" (Ctrl+P) always finds them.
- Shortcuts of an extension work when WikiManitas does not use the same keys itself.
- Some extensions let you log in at a website. That happens in a separate window of WikiManitas, on the website itself, because the extension cannot use the login in your browser. Removing the extension also removes that login.
- There are no bookmarks of a browser and no downloads.
- An extension for Wikipedia finds here what it expects around the text of an article, such as the title and the tools. You only see those when it adds something to them. What changes the menus or the skin of Wikipedia itself does nothing here, and neither does what needs you to be logged in.
- *Who Wrote That?*: the data come from WikiWho, a service on servers of Wikimedia. The first time for an article can take a minute. It works for some of the languages of Wikipedia.
- *Swift Bookmarks for Diigo*: click its button to log in at Diigo the first time. It does not change the website of Diigo itself, and cannot move bookmarks from your browser. A screenshot only works on Windows. Some small pictures in the library may be missing.
- *Tab Center Reborn*: the dot for changes that are not published yet is not in its list; pinning and muting tabs, containers and private windows do not exist here.
- Such an extension sees the page in the preview. It cannot reach the rest of the app. If it may use a website, it can send the text of the page there, so look at the list before you click "Install and allow". It never gets your login at Wikipedia or the cookies of your browser, and can only read from a wiki. The websites of Wikimedia that it reads from are in that list too.

### Updating extensions

The app looks once a day for newer versions of the extensions in the catalog that you installed, and installs them by itself. What an extension remembered stays, and so does your choice for other screens. One that is switched off is updated too, but stays off.

If a new version may do more than the one you have, such as use another website, nothing is installed. Under *Extensions* you then see that it waits. Click "Update", read what it may do, and choose "Install and allow", or keep the version you have.

Do you want to decide about each update? Take away the tick at "Update extensions from the catalog by itself". The catalog still says when there is a newer version.

### Where an extension works

An extension for Firefox works in previews. If it adds something to the menu of a right-click, you also find that in text fields, such as the editor; it gets the selected text when you choose it. Text fields are good for extensions that look something up, such as *Translate Now* and *Wikimedia Commons Search*.

Do you want to use it on the other screens of WikiManitas too, such as Settings, the log and lists? Tick "Also on other screens of the app". You only see that tick when it makes a difference, and it is off at first. It is useful for *Middle Click On Page Closes Tab*, *Double Click On Page Closes Tab*, *Delete Tab* and *ScrollKey*.

- On other screens an extension notices what you click and press. It cannot see or change what is on the screen, and cannot press a button. So *Wikipedia Peek*, *Who Wrote That?* and *Multi Links Plus*, which show something in the page itself, still only work in previews.
- The other screens have no web address. So there, *Translate Now* only offers to translate text that you selected, not the whole page.
- It does not hear what you type in a field, or a click on a button. The keys that WikiManitas uses itself do not reach it either.
- Where an extension adds something to the menu, the menu still has "Copy" for selected text, but not "Cut" and "Paste". Hold Shift while you right-click for that one. A field for a password always has the ordinary menu.
- It does not work in IABot, because that is a website in a window of its own.
- When you update an extension, your choice stays.

Extensions made for the editor of WikiManitas work in the editor, when you click their button or "Check text".

### Scripts from your wiki account

Do you load scripts in your `common.js` or `global.js` on Wikipedia? They can work in the previews of WikiManitas too.

1. Log in, and go to "Extensions" in "Settings".
2. Under "Scripts from your wiki account", click "Show my scripts". The app looks at `common.js`, `vector.js` and `vector-2022.js` on your default wiki and the other wikis that you use, and at `global.js` and `common.js` on Meta.
3. Tick what you want to use. Nothing is ticked at first. "What you wrote on this page yourself" is the code on your page that does more than loading other scripts.

The app always keeps them up to date: it fetches them again when it starts, and once an hour while it is open. So a change by the author of a script also comes here by itself, as on Wikipedia.

- A script works on pages of the wiki where you load it. Those in `global.js` work on every wiki.
- Scripts do not get your login, and can only read from a wiki. So a script that shows something, such as colours for links, can work. One that edits, such as Twinkle, cannot.
- There is one exception: a script with a link that puts a template on top of a page, such as `Gebruiker:Smile4ever/SpeedyNuweg.js`. The page then opens in the editor with the template and the edit summary filled in. You check the difference and publish it yourself. Its keys work after you click in the preview.
- Gadgets that you ticked in your preferences on the wiki are not in the list, and neither are scripts whose name is put together by other code.
- Only scripts on the websites of Wikimedia can be used.
- A preview has no menus of Wikipedia. What a script adds to the tools is above the text; what changes the rest of the page does nothing.

### User scripts

A user script is one file ending in `.user.js`, as for Greasemonkey, Tampermonkey or Violentmonkey. It works in previews and on the changes of your [watchlist](watchlist.md).

| User script | What it does here |
|---|---|
| [Firepatrol](https://greasyfork.org/scripts/8135) | on your watchlist: M or F9 marks the change as patrolled and goes to the next one, T thanks its author |

Firepatrol is in *Catalog* too. For another script, save its file and use "Install from a file". Only simple scripts work: the app says so when one asks for something it does not have, such as cookies.

- On your watchlist a script can only patrol or thank right after you press a key, and once for each key. Both are public. T does not ask you to confirm.
- Some scripts need other files, such as jQuery. The app fetches them once, when you install the script, and shows where they come from.
- When there is no next change, the watchlist stays open.
- In test mode nothing changes on the wiki.
- When you switch off the shortcuts with single letters, scripts do not get those letters either.

Do you want to make one? See [Writing an extension](../writing-extensions.md).

## Advanced

Leave this alone unless you know why you are changing it.

| Setting | Explanation |
|---|---|
| "API address" | the address of your default wiki. Choosing one under "General" fills it in. Must start with `https` |
| "Client ID for logging in through the browser (OAuth)" | only there with the API address of a wiki outside Wikimedia: ask the people who run it |
| "Address of the risk service (Lift Wing)" | where the score for vandalism comes from |
| "Address of the Wikidata query service" | for queries on Wikidata |

## About WikiManitas

- the version number
- "What is new?": what changed in the [newest versions](getting-started.md#new-versions)
- "Show the welcome screens again"
- "Look on GitHub once a day for a newer version" (on by default)
- "Check now"
- "The last internal error of the app": only there when something went wrong inside the app. You can change the text before you report it, or delete it
- "Report a problem": see [Troubleshooting](troubleshooting.md#the-app-itself)
