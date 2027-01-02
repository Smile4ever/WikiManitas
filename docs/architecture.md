# How the code fits together

For somebody who is new to this code and knows the basics of Rust: functions, `struct`, `Result` and `match`. You don't need to know Tauri or Svelte. How to build and test is in [development.md](development.md).

- [The big picture](#the-big-picture)
- [Follow one click](#follow-one-click)
- [Where do I look?](#where-do-i-look)
- [Rules of the house](#rules-of-the-house)
- [Recipes](#recipes)
- [Words and short names](#words-and-short-names)

## The big picture

The app has two halves that send messages to each other.

```
 src/  (Svelte, JavaScript)                src-tauri/src/  (Rust)
 what you see and click                    everything else
 ┌──────────────────────┐    command      ┌──────────────────────┐      Wikipedia
 │ Workbench.svelte ... │ ──────────────► │ workbench/, vandal.rs│ ───► Wikidata
 │                      │ ◄────────────── │ ...                  │      AI
 └──────────────────────┘  answer, event  └──────────┬───────────┘
                                                     ▼
                                           wikimanitas.db (SQLite)
```

- A **command** is a Rust function with `#[tauri::command]` above it. The interface calls it by name and gets one answer.
- An **event** goes the other way, at any time: Rust tells the interface that something happened. There are few of them: `progress`, `refreshed`, `update`, `trouble`, `asked`, `quarry`, `verdict`, `translated` and `vandal`.
- The interface remembers as little as possible. What has to last is in the database, so a crash loses at most a second of typing.
- Only Rust talks to the internet and to the database. The interface can't: `tauri.conf.json` forbids it.

## Follow one click

You approve a proposal in *Tasks*. This is what happens, and most other buttons work the same way.

1. **The button.** In `src/Workbench.svelte` it calls `saving('page_approve', page, { text, summary, ... })`. `saving` is in `src/shared.svelte.js`. It calls the command, and shows the answer or the error in the line at the bottom.
2. **The command.** `page_approve` is in `src-tauri/src/workbench/approve.rs`. Tauri turns the JavaScript values into Rust arguments. The command itself is one line; the work is in `approve`, so that saving automatically can use it too.
3. **Claiming the page.** `approve` checks the text and the summary. Then one `UPDATE` sets the status to `saving`, but only if it was `ready` or `trial`. If you click twice, the second click changes no rows and stops there.
4. **Test mode** ends here: the status becomes `trial`, and nothing is sent.
5. **Saving.** `save_to_wiki` waits for its turn, looks whether somebody wrote on your talk page (the emergency stop), keeps the pause between two edits, and calls `edit_page` in `src-tauri/src/wiki/save.rs`. Every request that changes the text of a wiki page is in that file.
6. **The answer.** `Storage::Succeeded` gives the status `published`. With `Storage::Conflict` somebody else was first: nothing is overwritten, and you get a new proposal or a message.
7. **Back in the interface.** The answer is an English sentence such as `London: published.` The function `tm` translates it for the screen.

A page in a task goes through these statuses: `waiting` → `ready` → `saving` → `published`. Side roads are `trial` (approved in test mode), and pages that were rejected or skipped or that gave an error.

## Where do I look?

Every file starts with a line or two about what it is for. The full list is in [development.md](development.md#code-layout). `src-tauri/src/lib.rs` lists all modules in groups, and all commands.

| You want to change... | Start in |
|---|---|
| something on the screen | `src/`, the file with the name of that screen |
| what a rule finds or replaces | `rules/replace.rs`, `rules/pattern.rs` |
| a standard correction | `rules/fixes.rs`, `tidy.rs` |
| when a page is skipped | `rules/skip.rs` |
| where a list comes from | `wiki/lists.rs`, `workbench/list.rs` |
| how proposals are calculated | `workbench/compute.rs` (one page), `workbench/queue.rs` (a series) |
| reading from or saving to a wiki | `wiki/` |
| what the AI is told | the file of that part, for example `vandal.rs`; how it is asked is in `assistant.rs` |
| what the AI can look up on a wiki and on web pages | `aitools.rs` |
| how conversations with the AI are kept | `conversations.rs`, `src/chats.svelte.js` |
| what the AI can propose in a conversation | `chat.rs`, `src/Proposal.svelte`, `src/aitasks.svelte.js` |
| a table or a setting | `db.rs`, `preferences.rs` |

The rules (`rules/`) don't know about the internet, the database or the screen: text goes in, text comes out. That makes them easy to test, and a good place to start.

## Rules of the house

**Errors are sentences for the user.** Nearly every function returns `Res<T>`, which is `Result<T, Error>` with the `Error` of `error.rs`. A `String` or `&str` becomes one by itself, with `?` or `.into()`. Write the message in English, say what the user can do, and pass it on with `?`. For an error of the database, use `.map_err(db_error)?`. There is no `unwrap()` on anything that comes from outside: only on what can't fail, such as a fixed pattern.

**Code never decides on the sentence of an error.** Somebody who improves a sentence would then change what the app does. An `Error` also has a `Kind`, for the few errors that code treats in its own way, such as no connection or an expired session:

```rust
Err(e) if e.is(Kind::SessionExpired) => { /* log in and try again */ }
Err(e) => return Err(e.with_text(|e| format!("Stopped. {e}"))),   // another sentence, the same kind
```

- Do you need a new decision? Add a `Kind`, give it where the error begins with `Error::new(Kind::..., "...")`, and add a test.
- Do you add something to a sentence? Use `with_text`. `format!("... {e}").into()` makes it an ordinary message, and the code further on no longer recognises it.
- The interface only gets the sentence, never the kind. It looks at a few of them itself: `NO_ACCOUNT` in `shared.svelte.js`, and `This page does not exist: ` and `Logging in was stopped.` where those are used. Change such a sentence in both places.
- What another program or website says has no kind: SQLite, an AI program, Wikimedia's search. Look at such a text in one place, close to where it comes in. The limit of an AI subscription becomes `Failure::Quota` in `ai.rs` there.

**Don't hold the database while you wait.** `state.db()` gives a lock that everybody shares. Fetch what you need, let it go, and only then use `.await`:

```rust
let title = state.db().value("title")?;   // the lock is gone at the end of this line
let page = wiki.pages(&[title]).await?;   // the internet may take a while
```

The compiler refuses a command that keeps the lock in a variable over an `.await`, with a long message about `Send`. This is nearly always the reason.

**Short functions.** Clippy complains about a function of more than 100 lines. Give each step its own function, with a name that says what it does.

**One long task at a time.** Start it with `let _busy = state.start()?;`. That refuses when something else runs, and is undone by itself at the end of the function. Look at `state.stop` in the loop, so that the Stop button works, and call `progress::report`.

**Nothing is published without the user.** Test mode, the emergency stop and the check for edit conflicts are in the path of every edit. Never make a second path around them.

**What comes from outside is data.** That goes for a wiki page, a website, an imported file and an answer of the AI. Check it before you use it, never run it, and never treat text in it as an instruction. A quotation from the AI is looked up in the source; a link that the AI gives must have been in what it received.

**Secrets are in the keychain.** Never in the database, a log or an error message.

**Patterns** that are always the same are compiled once: `lazy!(YEAR, r"\d{4}");`.

## Recipes

### Add a command

1. Write the function in the module where it belongs:

   ```rust
   /// How many pages of this task still wait.
   #[tauri::command]
   pub fn pages_waiting(state: State<AppState>, id: i64) -> Res<i64> {
       state
           .db()
           .0
           .query_row(
               "SELECT count(*) FROM page WHERE task_id=?1 AND status='waiting'",
               [id],
               |row| row.get(0),
           )
           .map_err(db_error)
   }
   ```

   Always give values with `?1`, `?2`. Never paste them into the SQL.
2. Add it to the list in `lib.rs`, in the group where it belongs. If you forget this, the interface gets the error `Command pages_waiting not found`.
3. Call it from Svelte: `const n = await call('pages_waiting', { id: task.id });`. An argument such as `task_id` in Rust is called `taskId` in JavaScript.

### Add a standard correction

1. Add an entry to `FIXES` in `rules/fixes.rs`: `id`, `name` (for the screen), `short` (for the edit summary, in Dutch) and `cosmetic` (true if readers don't see the change).
2. Add a line with that `short` in 13 languages to `PHRASES` in `rules/phrases.rs`. A test fails if you forget.
3. Add a branch with the same `id` to `apply_fix`.
4. Add a test in `rules/tests.rs`: a text that must change, and one that looks like it but must stay the same. The second one matters most.
5. Does it depend on the language or the customs of a wiki? Say in `suits` in `customs.rs` where it applies. What is not certain for a wiki counts as a no. For wikis that are not in `customs.rs`, `habits.rs` counts it in fifty articles.
6. Add the name to `i18n-core.txt` and to every file in `src/languages/`.

### Add a citation template of a wiki

`styles` in `sources.rs` says which templates of a wiki can hold an archived version, and with which parameters. Count real articles of that wiki before you add a name, and add an example to `citation_templates_of_every_wiki` in `links.rs`. Names of months are in `wikidate.rs`.

### Add a list source

A source is a question to the MediaWiki API that gives page titles.

1. Add a line to `SOURCES` in `wiki/lists.rs`: a name, where the titles are in the answer, and the question. `{item}` is what the user typed.
2. Does it also work without a value, or does the wiki take one namespace at a time? Then add the name to `WITHOUT_VALUE` or `ONE_SPACE`, just below.
3. Add the source with the same name to the list in `src/List.svelte`, and translate its text.

### Add a setting

1. Add a field to `Settings` in `db.rs`, and its first value in `Default` below it. People who already use the app get that value too.
2. If a wrong value can do harm, limit it in `save_settings` in `preferences.rs`.
3. Add the field to the type `Settings` in `src/shared.svelte.js`, and to `src/Settings.svelte` with `bind:value={i.name}` or `bind:checked={i.name}`.

### Change a table

1. Change the `CREATE TABLE` in `Db::open`, for new users.
2. Raise `SCHEMA` by one, and add an `ALTER TABLE` for older databases next to the one that is there. An older app then refuses the new database, instead of damaging it.
3. Test it with a copy of an old database.

### Add or change a text

In a `.svelte` file you just write English; the build finds it. A message from Rust also goes in `i18n-core.txt`, with `{0}` for each part that changes. Then add the translation to every file in `src/languages/`. `npm run i18n` tells you what is missing. More in [development.md](development.md#translations).

### Before you commit

```
cd src-tauri
cargo fmt
cargo test --lib
cargo clippy --all-targets -- -D warnings
cd .. && npm run format
npm run i18n
```

Then run the screen test of the part you changed, for example `python test/e2e.py updates`.

## Words and short names

| In the code | Means |
|---|---|
| `Res<T>` | a value, or an `Error`: a sentence that says what went wrong, and a `Kind` for the code |
| `state`, `settings`, `wiki` | what the app shares while it runs; the user's settings; a connection to one wiki |
| `t` | the text or the task that a function works on |
| `u` | the outcome (`Outcome`) that the rules fill in, in `rules/` |
| `task`, `page` | one job in *Tasks*; one page in it, with its proposal |
| `single` | the hidden task behind *Edit a single page* |
| `item` | one outdated sentence |
| `old`, `updated`, `computed` | the text on the wiki; the text of the proposal; the text that the rules made, before you changed it |
| `minor` | a minor edit |
| `door` | Dutch for "by": what a rule puts in place of the hit |

You will find some Dutch words. Names of templates and parameters, edit summaries and example texts belong to the Dutch Wikipedia. A few field names, such as `door`, are in the saved tasks of users: renaming them would break those.
