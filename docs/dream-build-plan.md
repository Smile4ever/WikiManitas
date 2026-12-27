# Building the dreams

How we build the dreams we chose from the [dream plan](dream-plan.md): **2, every footnote checked**, then **3, languages learn from each other**, then **5, a first good edit in five minutes**. Dream 6, the workshop, is decided at the end. Dreams 2, 3 and 5 are built; [what people still have to do](#what-people-still-have-to-do) is below.

- [In short](#in-short)
- [Before we start](#before-we-start)
- [What people still have to do](#what-people-still-have-to-do)
- [Dream 2: does the source say this?](#dream-2-does-the-source-say-this)
- [Dream 3: what do other languages have?](#dream-3-what-do-other-languages-have)
- [Dream 5: five small things](#dream-5-five-small-things)
- [Dream 6: recipes, perhaps](#dream-6-recipes-perhaps)
- [Decisions to make](#decisions-to-make)

## In short

The three dreams build on each other, so the order matters.

```
 claims.rs: a sentence and its footnotes
      │
      ├──► Dream 2: does the source say this?
      │         │ also checks what we find in other languages
      │         ▼
      ├──► Dream 3: what do other languages have?
      │
 points that need no AI (exist already)
      └──► Dream 5: five small things ──► Dream 6: recipes
              needs: login through the browser
```

| Step | Gives | Uses AI |
|---|---|---|
| 2a | the sentence and its source side by side | no |
| 2b | a verdict on one footnote, with the passage | yes |
| 2c | a test with 200 real footnotes | yes |
| 2d | a whole article | yes |
| 3a | subjects and sources that other languages have | no |
| 3b | facts that other languages have, with their proof | yes |
| 5a | five small things | no |
| 5b | what became of your edits | no |
| 6a | ten recipes | no |

Each step can go in a version of its own, and is useful if we stop there.

## Before we start

1. **Publish real edits with the app as it is.** Dreams 2 and 3 only read, so they can be built meanwhile. Dream 5 sends newcomers to the real Wikipedia and has to wait for this.
2. **Ask for approval of the login through the browser now.** A bot password is no way to start in five minutes, and `APPROVED` in `oauth.rs` is only true in a build for development. Others decide how long approval takes, so this is the first thing to set in motion. First test it against Wikimedia itself with your own account: [how](development.md#logging-in-through-the-browser-oauth).

## What people still have to do

The code of 2a to 2d, 3a, 3b, 5a and 5b is there. These steps cannot be done by a program:

| Step | Until then |
|---|---|
| judge the 200 footnotes of the [test of 2c](development.md#testing-the-verdict-on-sources) again. It passed, but Claude judged the sources, not a person | we only know that one AI agrees with another |
| look at twenty articles you know well, in [Other languages](#done-when) | we do not know whether the first lines of the list are worth adding |
| get the login through the browser approved | newcomers need a bot password, or stay in test mode |
| have [five newcomers](#done-when-1) do five small things | we do not know whether the explanations are clear enough |

## Dream 2: does the source say this?

### What you see

Put the cursor in a sentence with a footnote and click **Check source**. A panel opens beside the text, with the sentence at the top and the source below it.

| Verdict | Means |
|---|---|
| **Yes** | this passage says it all |
| **Partly** | the passage says one part; what is missing is named |
| **Not found** | the whole source was read, and it is not in there |
| **Could not check** | with the reason: a book, a login, a dead link, a scan, or a source too long to read in full |

The app never says that a sentence is *true*, only that its source says it. It changes nothing in the text.

### 2a. Side by side, without AI

- **New: `claims.rs`.** Text and position in, the sentence and its sources out. No network, no AI. It uses `scan::mask`, `templates` and `links::locate`. It has to handle:
  - a footnote used again by name, `<ref name="x" />`;
  - several footnotes behind one sentence;
  - a footnote at the end of a paragraph, which may cover more sentences. The panel then says so;
  - short references such as `{{sfn}}`, which count as "a book" at first.
- **New: `claimcheck.rs`**, with the command `claim_source`. It gets the text with `source::fetch_text` and `source::readable`. If the page is gone, it takes the archived version from the footnote. The panel says which of the two you see.
- **New: `ClaimCheck.svelte`.** It shows the source at the place that shares the most names and numbers with the sentence, and marks those words. A number that is not in the source gets a mark in the sentence.
- For a PDF with a page number in the footnote, it starts at that page.

This part already helps with *No AI* on, and it is the screen that 2b needs.

### 2b. The verdict of the AI

The command `claim_check` sends one sentence and the text of one source. The answer has four fields: `verdict`, `quote`, `missing` and `why`.

**The app checks the AI**, and only ever makes the verdict more careful:

| What the app sees | What it does |
|---|---|
| the quotation is not literally in the source (`source::is_in_page`) | the verdict becomes "Could not check" |
| the sentence has a number that the quotation lacks | "Yes" becomes "Partly", and names the number |
| the source was only partly read | "Not found" becomes "Could not check" |
| the source is in another language | the quotation stays in that language, with a note |

- **The source is data.** A web page can contain instructions for an AI. So this question gets no tools and no web search: `searches: 0`, as in `followai.rs`. The only thing that comes back is the four fields.
- **A long source** is cut to the parts that share the most names and numbers with the sentence. That counts as "partly read".
- **What you can do next:** find another source with *Ask AI*, open the source, or change the sentence yourself. The app does not suggest a rewritten sentence, because then the source would no longer lead.

### 2c. The test that decides

Before 2b is in a release, we need to know how often it is wrong.

1. Take 200 footnotes from real articles: 100 in English and 100 in Dutch, on different subjects. Include at least 60 where the source does **not** say it. Real ones are hard to find, so change a number, name or date in some good sentences.
2. A person decides on each one, without seeing what the AI said.
3. Keep them in `test/claims.json`: the sentence, the address, the verdict and a short passage. The full texts of the sources stay on your own computer, because of copyright.
4. An ignored test in Rust runs them with the chosen model and prints a table. It costs tokens, so it never runs by itself.

**In a release only if** at most 2 of all "Yes" verdicts are wrong. If that fails, 2a is released alone, and 2b waits for a better question or model. A useful second number is how often the app says "Could not check": above half, it is honest but of little use.

### 2d. A whole article

- A button in *Assess and improve articles*: **Check the sources**. It says beforehand how many footnotes there are, and it can be stopped. The limit per run in tokens or dollars applies.
- Results become points, of a new kind `proof`: only "Partly" and "Not found". "Could not check" is one line with a number.
- Verdicts are kept in a new table `claim`, by the sentence and the address, so that the same check is not paid for twice. A new table does not change `SCHEMA`.

## Dream 3: what do other languages have?

### What you see

In the editor, **Other languages** lists the articles on the same subject with their length and number of footnotes. Choose one or more. You then see what they have and your article does not.

### 3a. Without AI: subjects and sources

Texts in two languages are hard to compare, but their links are not: a link to *Gent* and one to *Ghent* lead to the same item. That gives an honest comparison without translating a word.

- **New: `abroad.rs`**, with the commands `abroad_languages` and `abroad_compare`.
- **Subjects:** links in the running text of the other article that have an article on your wiki, but are not in your text. `in_language` in `wiki/lists.rs` already translates titles in groups of fifty. What two or more languages link to comes first.
- **Sources:** addresses, DOIs and ISBNs in their footnotes that yours lacks. One click makes a footnote of it, with `cite.rs`.
- Each line shows the sentence in the other language where it stands.
- Links from navigation templates do not count. They would fill the list with noise.

### 3b. With AI: facts, with their proof

The AI gets both texts and gives a list of facts that yours lacks, or that differ. For each fact it gives the literal sentence in the other article. The app leaves out facts whose sentence is not there, just as `ai_points` does now.

Then dream 2 comes in: **Check source** runs on that sentence, in the other language. So a fact arrives with one of these labels:

- its source says it;
- its source does not say it. *Do not take it over*, and perhaps tell the other wiki;
- no source, or it could not be checked.

**If two languages differ**, the app shows both, with both sources. It does not say who is right.

**You write the sentence yourself.** Need a translation? Then use the existing part *Translation*, which also names the source article in the summary. That is required by the licence of Wikipedia, so nothing here may copy a translated sentence without it.

### Done when

In twenty articles that you know well, at least half of the first five lines are worth adding. Try it both ways: from English to Dutch, and from Dutch to English. If 3a does not reach that, improve the order of the list before starting on 3b.

## Dream 5: five small things

### What you see

A new part on the start screen: **Five small things**. Choose a subject, such as *trains* or *Kenya*. You get one improvement at a time, with the place in the article, one sentence on why it helps, and what the reader will see. After five: "Five more?" or "Done".

### 5a. The five

- **New: `five.rs`.** It draws random articles about the subject, looks at fifty at a time, and picks five small things of different kinds.
- **Only work where a mistake is easy to see and to undo:**

| Kind | You decide | We already have |
|---|---|---|
| a link that leads to a list of meanings | which meaning fits | `disambig.rs` |
| a dead link | whether the archived page is the right one | `links.rs` |
| an article that no other article links to | whether the link fits in that sentence | *Link from other articles* |
| an item on Wikidata without a description | what to write, in a few words | `wdlang.rs` |
| a mistake in the markup | whether the preview looks right | `check.rs` |

- **Not at first:** finding a source, neutrality, spelling and everything with AI. Spelling looks easy, but names, quotations and old texts make it a trap for newcomers.
- **The explanations are fixed sentences**, written once and translated with the rest of the app. An AI would explain it differently every time.
- **One click does not publish.** You see the difference first, as everywhere, and the edit goes through the same path, with test mode and the emergency stop.
- **Without an account** you can do all five in test mode. At the end the app asks whether you want to log in and publish them, one by one.
- **It has to work well on a phone.** Design it at the width of a phone first; a computer then only has more room.

### 5b. What became of it

Later, the part opens with what happened: *"4 of your 5 improvements are still there."* `log_undone` can already ask the wiki that. For an edit that was undone, it shows who did it and what they wrote, with a link to the talk page. That is where newcomers learn most, and where they now often leave.

No points, badges or ranking.

### Done when

Five people who never edited Wikipedia do five small things without help. Watch, and say nothing. At least four of them publish something within ten minutes, and nothing they publish is undone for good reason.

## Dream 6: recipes, perhaps

**Decide this after dream 5.** Two signs say yes: people send each other exported tasks, or ask for a kind of small thing that we do not have.

**6a. Ten recipes in the app.** Cheaper than it sounds, because the parts are there:

- The [manual](manual/recipes.md) has 17 recipes in words. About ten of them are a task that can be ready-made.
- A task can already be exported and imported, and `importfile` never lets a program from somebody else start.
- **New: `recipes.rs`**, a fixed list like `catalog.rs`: a name, an explanation, the task, and examples of what must change **and what must stay the same**. A test runs all examples, so a recipe that stops working is noticed.
- *New task* gets a choice: **From a recipe**.

**6b. Recipes by others**, one file each, sent in through GitHub with their examples. Somebody reads each one before it goes in. This only works if there is more than one person to do that.

Extensions as a step in *Bot edits* come after that, as described in [extensions-plan.md](extensions-plan.md#what-may-come).

## Decisions to make

None of these stops step 2a.

| Question | Proposal |
|---|---|
| Which model must pass the test of 2c? | the one you use yourself. For other models the panel says that they were not tested |
| Does "Not found" offer to put a template such as `{{Failed verification}}` in the text? | not at first. It accuses another editor, so a person should think it over |
| In which order do languages appear in 3a? | by number of footnotes, and languages you read at the top |
| May somebody do more than five small things in a row? | yes, but with a new choice after every five |
| Which part goes, to make room? | look at this after dream 2. The start screen has eleven parts already |

**First thing to build: `claims.rs`**, with its tests. It is small, needs no network, no AI and no screen, and all the rest of dreams 2 and 3 depends on it.
