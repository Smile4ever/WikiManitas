# Settings

Open them with the button at the top right, or find one with Ctrl+P. Choose a group on the left. "Save" saves all groups at once. As long as you see "Not saved yet.", you can go back with "Discard". Test mode, your accounts and the position of the tabs take effect immediately.

- [General](#general)
- [Accounts](#accounts)
- [Publish](#publish)
- [Outdated sentences](#outdated-sentences)
- [AI](#ai)
- [Storage](#storage)
- [Advanced](#advanced)
- [About WikiManitas](#about-wikimanitas)

## General

| Setting | Explanation | Default |
|---|---|---|
| "Default wiki" | the wiki on which every new tab starts | en.wikipedia.org |
| "App language" | twenty languages, or "System language" | system |
| "Single letters as shortcuts (G approves, A rejects)" | turn this off if you hit keys by accident | on |
| "Colours in wikitext" | colour for templates, links and footnotes | on |
| "Show the tabs in a column at the side" | | off |
| "Play a sound when a task has finished" | only for jobs of more than five seconds that you did not stop yourself | off |

## Accounts

See [Accounts](start-screen-and-tabs.md#accounts).

## Publish

| Setting | Explanation | Default |
|---|---|---|
| "Test mode: do not publish approved proposals" | the same as the button at the top right | on |
| "Mark edits as bot edits" | only if your bot approval covers this kind of edit | off |
| "Minimum number of seconds between two edits" | 0 to 300 | 5 |
| "Watchlist" | whether pages you edit are added to your watchlist | "As in my preferences on Wikipedia" |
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

See [Using AI](using-ai.md) for the route, the model, the limits and the archive.org keys. "No AI: hide everything that uses it" [turns AI off completely](using-ai.md#working-without-ai). You also find here:

| Setting | Explanation | Default |
|---|---|---|
| "Sentences per round" | for outdated sentences, 1 to 100 | 10 |
| "Searches per sentence" | how often the AI may search the web, 0 to 10 | 3 |
| "For outdated sentences, learn from what I rejected or edited" | | on |

## Storage

Here you see how large the database is.

- **"Delete old texts"** removes the full text of pages you finished more than 30 days ago. The log and reverting keep working; you just no longer see the difference in the app.
- **Backups:** see [Backups](safety-and-privacy.md#backups).

## Extensions

An extension is a small program by somebody else that adds buttons and checks to the editor. Not on Android.

1. Click "Install from a file" and choose a `.zip` or `.xpi` that was made for WikiManitas.
2. Read what it may do, and click "Install and allow". WikiManitas does not check who made it, so only do this if you trust that person.
3. In the editor there is now a button "Extensions". What an extension proposes comes in your text; look at the difference before you publish. Its checks are in "Check text".

An extension cannot publish, log in, reach the internet or open your files. It can still propose something that looks right and is wrong.

Under *Extensions* you also switch one off, see what it wrote the last time, or remove it. If it fails three times in a row, the app switches it off. To update one, install the newer file; what it remembered stays. Extensions for a browser do not work here.

Do you want to make one? See [Writing an extension](../writing-extensions.md).

## Advanced

Leave this alone unless you know why you are changing it.

| Setting | Explanation |
|---|---|
| "API address" | the address of your default wiki. Choosing one under "General" fills it in. Must start with `https` |
| "Client ID for logging in through the browser (OAuth)" | for your own OAuth app |
| "Address of the risk service (Lift Wing)" | where the score for vandalism comes from |
| "Address of the Wikidata query service" | for queries on Wikidata |

### Registering your own OAuth app

With your own client ID you can [log in with the browser](getting-started.md#logging-in-with-the-browser).

1. Log in on Meta-Wiki in your browser, with a confirmed email address.
2. Open "Register your own OAuth app" and click "Open the registration form". The name, the description and the callback address are already filled in.
3. Leave the project at all projects, and "confidential" off.
4. Tick the permissions that the app lists.
5. Send the form and copy the "client application key" to the field. You do not need the secret.
6. Click "Save" and log in under Accounts. Until Wikimedia approves the app, only you can use it.

## About WikiManitas

- the version number
- "Show the welcome screens again"
- "Look on GitHub once a day for a newer version" (on by default)
- "Check now"
- "Report a problem": see [Troubleshooting](troubleshooting.md#the-app-itself)
