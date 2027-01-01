# The dream plan

What WikiManitas could become if nothing holds us back, and the small steps that lead there. Written on 27 December 2026, at version 0.18.0. Nothing here is promised. What the app can do today is in [features.md](features.md).

**Built since then:** dreams 2, 3 and 5, and the ready-made tasks of dream 6. They still have to prove themselves with people: what is left is in [dream-build-plan.md](dream-build-plan.md#still-open). Under each dream, "We already have" and "First step" are as they were on 27 December 2026.

- [The dream](#the-dream)
- [What never changes](#what-never-changes)
- [Six dreams](#six-dreams)
- [The road](#the-road)
- [How we know it works](#how-we-know-it-works)
- [What could stop us](#what-could-stop-us)
- [What we leave out](#what-we-leave-out)
- [Start here](#start-here)

## The dream

> **Every sentence on Wikipedia has somebody looking after it.**

Wikipedia is good at writing things down, and bad at noticing when they stop being true. A mayor leaves office, a link dies, a source is withdrawn, and thousands of sentences in hundreds of languages are quietly wrong. No group of volunteers can reread all of that.

WikiManitas can do the rereading. It finds what has aged, broken or lost its proof, brings it to somebody who understands the subject, and has the evidence and a proposal ready. That person decides in seconds what used to take half an hour.

**A morning in 2031.** Amina has ten minutes on the train. Her phone shows six sentences about Kenyan rivers, the subject she follows. For one of them, a dam was finished last month: the new source is beside the old sentence, with the passage marked. She corrects a word and publishes. An editor in Porto sees that the Portuguese article has the same old sentence. By evening it is right in nine languages, and nine people have each checked their own.

Today WikiManitas is a tool for editing many pages. The dream is a tool for **looking after knowledge**.

## What never changes

The bigger the dream, the more these matter.

1. **A person decides.** The app may search, compare and propose without limit. It never decides what is true.
2. **Evidence before text.** A proposal shows its source, and the passage in it. Without proof, it is a question and not a proposal.
3. **The wiki makes the rules.** Every wiki decides about bots and AI. The app follows, also when that makes a dream smaller there.
4. **It works without AI.** Each dream needs a useful form with *No AI* switched on.
5. **Your work is yours.** No account with us, no hidden counting, and free software forever.

## Six dreams

### 1. The encyclopedia that notices

**The picture.** You follow facts, not only pages. When a fact changes, you get every sentence that still says the old thing, on every wiki you work on.

- **We already have:** outdated sentences, comparing an infobox with Wikidata, searching a dump.
- **First step:** one kind of fact, on one wiki. Take the heads of municipalities from Wikidata, find the articles that name the previous one, and make a task of them.
- **The hard part:** Wikidata is sometimes the one that is wrong. The app has to ask "which of the two is right?", never "shall I update this?".

### 2. Every footnote checked

**The picture.** Point at a sentence and see whether its source really says so: yes, partly, no, or cannot be read. An article shows at a glance where its proof is thin.

- **We already have:** a check whether a quotation really is on a page (`source.rs`), reading of web pages and PDF files, archived versions.
- **First step:** a button *Does the source say this?* for one footnote in the editor. The AI points at a passage, and the app checks that the passage exists word for word.
- **The hard part:** books and paywalls. "I could not read it" must be an honest and common answer. A wrong "yes" is worse than no check at all.

This is the dream that suits WikiManitas best. Many tools use AI to produce text. This one uses it to test text, which is what Wikipedia needs more.

### 3. All languages learn from each other

**The picture.** Beside your article you see what other languages know about the subject and yours does not, with their sources. Small Wikipedias get the same tools as the English one, from the first day.

- **We already have:** translating with converted links and citations, the customs of 14 Wikipedias, and learning those of any other wiki from fifty articles.
- **First step:** *What do other languages have?* for one article: a list of the sections, facts and sources that yours lacks. No translation yet, only the list.
- **The hard part:** languages differ for good reasons, and a mistake must not spread faster than before. So every language keeps its own editor who decides.

### 4. Doing it together

**The picture.** Forty people clear a list of ten thousand dead links in a weekend. Nobody does the same page twice, everybody sees the counter move, and doubtful cases get a second pair of eyes.

- **We already have:** tasks that can be exported, and problem lists that are ticked off on a wiki page.
- **First step:** a shared task without a server. The list is on a wiki page, the app marks which pages you are working on, and ticks them off when they are published.
- **The hard part:** two people claiming the same page at once, and not flooding the history of that wiki page. It has to be pleasant with three people before we try forty.

### 5. Your first good edit in five minutes

**The picture.** Somebody who never edited opens the app, chooses a subject and makes a real improvement that stays. The app explains why it is one. After fifty edits they know the customs of their wiki without having read a page of rules.

- **We already have:** points to improve in an article, the editor, an app for Android, and an interface in 20 languages.
- **First step:** a part called *Five small things*: five improvements to one subject, one at a time, each with one sentence of explanation.
- **The hard part:** newcomers trust the app too much. They should only get work where a mistake is easy to see and to undo.

### 6. A workshop where everybody adds tools

**The picture.** An editor in Jakarta makes a check for Indonesian place names. A week later it runs in forty languages. The best part of WikiManitas is something we never thought of.

- **We already have:** extensions for the editor and for pages, user scripts, a catalog, import from AutoWikiBrowser.
- **First step:** ten recipes in the app: ready-made tasks with a list, rules and an explanation, that you open, try and change. Only then more for extensions, as in [extensions-plan.md](extensions-plan.md#what-may-come).
- **The hard part:** a shared recipe multiplies its mistakes. Each one needs examples of what must change and what must stay the same, just like our own corrections.

## The road

No dates, because this is volunteer work. A stage is done when it has been proven, not when it has been built. The code of stages 2 to 4 is there, but on 1 January 2027 we are still in stage 0: almost 1,000 edits were published, by one person.

| Stage | What we do | Done when |
|---|---|---|
| **0. Real** | from a simulated Wikipedia to the real one | 500 published edits by at least 5 people, each checked afterwards, and no serious mistake left open |
| **1. Trusted** | log in through the browser, translations read by native speakers, a talk page on Meta-Wiki, a good first hour | 50 people who use it every month, and one community that recommends it |
| **2. Proof** | dream 2 | in a test with 200 footnotes checked by hand, at most 2 of the app's "yes" answers are wrong |
| **3. Languages** | dream 3 | in twenty articles you know well, half of the first five suggestions are worth adding |
| **4. Newcomers** | dream 5, and the recipes of dream 6 | four out of five people who never edited publish something within ten minutes |
| **5. The dream** | dreams 1 and 4, and everything meets: a fact changes, and people in many languages put it right the same day | we no longer remember how it went before |

The numbers are proposals. What matters is that each stage has one, set beforehand.

## How we know it works

One number counts most: **how many edits are still there after thirty days**. Not how many were made. A tool that makes many edits quickly can be a burden; a tool whose edits stay is a help.

- The log already marks edits that somebody else undid, so the app can show you your own number, on your own computer.
- Edits made after logging in through the browser get a tag on the wiki that names the application. Those can be counted in public, without the app sending us anything.

## What could stop us

| Danger | What we do |
|---|---|
| **One bad week.** Somebody publishes hundreds of wrong edits with the app, and a community bans it | limits for new users, the emergency stop, reverting a whole task, and visiting the communities before the users do |
| **AI becomes unwelcome** on more wikis | the dreams rest on finding and checking, not on writing. Those stay useful when a person writes every word |
| **Too much at once.** The app is already broad, and every part needs upkeep | one dream at a time. What nobody uses may go |
| **One maintainer** | clear code, small first tasks, and a second person who can make a release before stage 4 |
| **Money** | the app runs on your computer and costs us almost nothing. For travel, tests with users or translators we can look for a Wikimedia grant |

## What we leave out

- **Articles written by themselves.** Easy to make, and the opposite of the dream.
- **A score for each editor.** It rewards many edits instead of good ones.
- **A server of our own**, as long as wiki pages can do the job.
- **A company, advertisements or a paid version.**

## Start here

Two steps, in this order. The login through the browser, which was one of them, is done: Wikimedia approved it on 1 January 2027, and it works on Wikimedia itself.

1. **Have other people publish real edits.** The maker of the app published almost 1,000. Stage 0 asks for at least five people, and everything above rests on that. Note each surprise, and repair it.
2. **Test what has been built**, with people: judge the 200 footnotes, look at twenty articles you know well, and watch five newcomers. [The list](dream-build-plan.md#still-open).

The question to ask with each new idea: *does this help somebody look after a sentence?* If so, it belongs to the dream. If not, it can wait.
