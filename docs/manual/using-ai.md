# Using AI

AI is never required. Almost everything in WikiManitas works without it. The AI makes proposals; it cannot publish, read your files or start programs. It can only start a task if [you allow that](#ai-chat).

- [Where can you use it?](#where-can-you-use-it)
- [AI, help me!](#ai-help-me)
- [AI chat](#ai-chat)
- [Working without AI](#working-without-ai)
- [Choosing a route](#choosing-a-route)
- [Choosing a model](#choosing-a-model)
- [Usage and costs](#usage-and-costs)
- [Archive links](#archive-links)
- [Writing good instructions](#writing-good-instructions)
- [Agreements for each wiki](#agreements-for-each-wiki)
- [The rules of your wiki](#the-rules-of-your-wiki)

## Where can you use it?

| Part | What the AI does |
|---|---|
| "AI, help me!" | explain how something works in WikiManitas |
| AI chat | answer questions about pages, talk pages and users, and propose messages, edits and lists |
| Tasks | carry out an instruction on each page, choose a meaning for links to disambiguation pages, write a rule to find and replace from your description, estimate the risks of rules |
| Making lists | write a query for Quarry from your description |
| Fighting vandalism | judge and explain a change, and answer questions about it |
| Watchlist | sort changes by what you should check first, and tick pages you could stop following |
| Editing a single page | answer questions and propose edits, judge whether a source says what the sentence says, and name facts that another language has |
| Assessing articles | look for more points to improve, and check the sources |
| New article, translating | find sources, write a draft or translate |
| Wikidata | propose descriptions |
| Outdated sentences | propose a sentence that is up to date or does not go out of date |

The AI only starts when you click.

## AI, help me!

You do not know how to go on? Click "AI, help me!" at the top of the window. Then click a question, such as "What can I do on this screen?", or type your own. If the app shows an error, you can ask what it means.

The AI has this manual, and knows which part of the app you are in. It does not see what is on the screen, so say what you see if that matters. It explains, but does not click or change anything.

The answer stays open while you work, so you can do what it says. "Close" puts it away; the conversation is still there when you click the button again, until you close the app. Each question counts as usage, as everywhere with AI.

To ask about a page, a user or a guideline, use the AI chat.

## AI chat

Choose "AI chat" on the start screen, and ask your question. The AI looks things up on the wiki by itself. For example:

- "Are there new questions on my talk page? Propose answers."
- "What was discussed on the talk page of Coffee, and is anything still open?"
- "What does this user usually edit, and has anybody warned them before?"
- "Which articles link to Coffee and still mention the old name?"

Under "Fact check and update" are ready-made questions: fact check an article, find out what is outdated in it, or ask whether a claim is true and which reliable source says so. Type the title or the claim behind it. See [Fact check and update](editing-a-page.md#fact-check-and-update).

**What it can read.** Pages, talk pages and guidelines, the history of a page, the changes in an edit, users and their contributions, search results, links to a page, categories, logs and Wikidata. This works on every Wikimedia wiki. While it works, you see what it is looking at. Afterwards you find the list under "What the AI looked at", with links, so you can check it.

**Web pages.** The AI can search the web and read the pages it finds, and also an address that you give or that is in a footnote. It also reads PDF files, but not those with only scanned pages. It cannot read pages behind a login, pages that only appear with JavaScript, or sites that refuse the app. It should tell you when it could not read something. If "Searches per sentence" in the settings is 0, it does not search the web and reads no web pages.

**What it can propose.** Nothing happens until you click.

| Proposal | What you can do |
|---|---|
| "New subject on a talk page", "Reply on a talk page" | change the text, then click "Post on talk page". The app adds your signature |
| "Page to edit" | "Open page", or "Open and let the AI propose edits". In the editor you choose each edit yourself |
| "List for bot edits" | "Make a task with these pages" |
| "Find and replace" | check what is replaced, on which pages and when: now, once at a set time, or again and again. Then click "Start task" or "Schedule" |
| "New title for a page" | change the title or the reason, click "Move" and confirm |
| "Change on Wikidata" | check the statement, label or description, change it if you like, then click "Save". Removing a statement asks you to confirm |

**Find and replace, now or later.** Ask for example "Replace http://old.example/page with https://new.example/page everywhere, now" or "Do that every night at 3". This becomes a [task that starts by itself](scheduled-tasks.md). The edits wait for you in the task, unless you choose "Publish by itself", which needs a bot account with a bot flag; the AI cannot choose that for you. The text is replaced exactly as it is written; `\n` in it is a new line, for example to put a template on a line of its own. Links to a web archive stay as they are. This is not there on Android.

**Have the AI make, open and start tasks.** Tick "The AI may make, open and start tasks when I ask for it", below the conversation. It is off until you tick it, and then counts for every conversation. If you then ask for it, for example "Make that task and start it" or "Open my task about bridges", the app does so right after the answer, without another click.

- The edits always wait for you in step 4, "Review". The AI cannot choose "Publish by itself".
- A task of your own that publishes by itself, or that runs a program or module, only starts when you click "Start task".
- While the box is ticked, the AI gets the names of your newest 100 tasks on that wiki, with the number of pages and the first three.
- A task with an AI instruction that had no times yet looks at no more than 25 pages in such a run, because each page adds to your usage.

Without the tick, the AI makes a proposal and you click. This is not there on Android.

"Do not use" puts a proposal aside. The AI remembers what you did with its proposals for the rest of the conversation. In test mode, no message is posted.

"Stop" ends a question that takes too long. What was already used still counts as usage.

You can have several conversations at once, each in its own tab. "Ask AI" in the editor can look things up and make the same proposals, and "Ask AI" in Fighting vandalism starts a conversation about that change.

### Which AI answers

Above the input field you see which AI and which model get your next question, such as "AI: Claude Sonnet 5.6, via Claude Code". "Change" opens the settings.

Below each answer you see which model gave it. That can be another one: when a free model of OpenRouter is too busy, when the Anthropic API takes over from Claude Code, or when you changed the model since. With "Auto", you see which model Copilot chose, if Copilot says so. Answers from before version 0.23.0 do not have this line. It is also there in "AI, help me!", in the editor and with a new article.

### Going on later

The app keeps every conversation, with the proposals, your changes to them and what you decided. You can close the app and go on later, without asking the AI again.

- The start screen shows conversations with proposals that still wait for you, under "Continue".
- A new AI chat shows "Earlier conversations", also those about a page. Click one to go on, or "Delete" to put it in the trash.
- "New conversation" in AI chat keeps the old one in that list. In the editor there is one conversation per page, and "New conversation" puts the old one in the trash.
- The [trash](start-screen-and-tabs.md#the-trash) keeps what you deleted for 30 days. "Restore" puts a conversation back, with its proposals.

An answer that is still on its way when you close the app is lost. If the page changed in the meantime, the app says so when an edit no longer fits.

The AI can look up at most 30 things per question. If it needs more, it answers with what it has. A page can contain text that tries to mislead the AI, so read a message before you post it.

## Edits with AI text

- The app reminds you wherever you can take over something from the AI: AI makes mistakes, so check everything yourself before you publish.
- The edit summary of an edit with AI text gets `#AI` at the end, before the name of the app, also behind a summary you typed yourself. If you undo the AI text, the hashtag goes too. Others can then find such edits.

## Working without AI

In "Settings", under "AI", choose "No AI: hide everything that uses it" and click "Save". You can also choose this when you start the app for the first time. All buttons and parts that need AI disappear, and the app sends nothing to an AI service. Your keys and earlier proposals are kept, and you can turn AI on again at any time.

## Choosing a route

Set this in "Settings", under "AI". The routes that are free to start come first. A new user starts with GitHub Copilot, and on Android with OpenRouter. If you already used the app, your choice stays as it was.

| Route | What it costs |
| --- | --- |
| GitHub Copilot | every Copilot plan, also the free one, up to the limit of that plan |
| OpenRouter | nothing with a free model; with the others you pay for what you use |
| Ollama | nothing, but good models need a powerful computer |
| Claude Code | a paid Claude subscription |
| Codex | a paid ChatGPT subscription, Plus or higher |
| Anthropic API, OpenAI API | you pay for what you use. The list of models shows the prices |

The app finds Copilot, Claude Code and Codex by itself. If it doesn't, open "Advanced" and fill in the path, such as "Path to GitHub Copilot".

### Free to start

**"GitHub Copilot on this computer (every Copilot plan, also the free one)"**

1. Install [GitHub Copilot CLI](https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/install-copilot-cli). This is a separate program by GitHub. The Copilot extension of an editor such as VS Code is not enough. On Windows, do you have the desktop app of GitHub Copilot? That has this program in it, and the app finds it there. Then skip steps 1 and 2 if you are logged in to the desktop app.
2. Run `copilot login` in a terminal.
3. Click "Check again" in the app. You see the version, and "Model" lists the models of your plan.

With "Auto", Copilot chooses the model. With the free plan, that is the only choice. Each question uses AI credits or premium requests of your plan, and a question for which the AI looks things up uses more. If you have Copilot through an organization, it must allow Copilot CLI.

The app does not see your login details, and does not use your own settings, instructions and MCP servers of Copilot. If you are logged in to GitHub's own program `gh`, Copilot can use that login too. This route is new and was tested with a simulated service, so check the first answers well.

**"OpenRouter, log in with your browser (free to start, models of many makers)"**

OpenRouter is one service for models of many makers. This is the easiest way if you do not want to install anything:

1. Click "Connect to OpenRouter". Your browser opens.
2. Log in there, or create a free account. For the free model you do not have to pay anything.
3. Give permission. OpenRouter then gives the app a key of its own, so you do not have to copy anything.

The app asks the model a short question to test it. If something is wrong, you read what to do, with a button to the right page of OpenRouter. "Test the model" does the same again; with a free model it counts as one of your questions of that day. If you already have a key, choose "I already have a key". You can withdraw the key of the app at [openrouter.ai](https://openrouter.ai/settings/keys).

The list starts with three free models: GLM 5.3, Flint and Particle-1. When the one you chose is too busy, the app asks the next free one, and stays with that one until the round is done. It never moves on to a model that costs money, and a free model that you entered under "Another model" does not change. The ordinary GLM 5.3, without `:free` in its name, costs money. The models below the free ones also cost money, and are better. For those you first buy credit at OpenRouter; the app has a button for that. For any other model, choose "Another model" and enter its name as OpenRouter writes it, such as `openai/gpt-6.2-sol`. It must be able to use tools.

- A free model answers 50 questions a day, or 1000 once you have ever bought $10 of credit. When the AI looks something up, one question counts several times.
- The maker of a free model may use what you send to train it. You decide that in the [privacy settings](https://openrouter.ai/settings/privacy) of OpenRouter; if you do not allow it, some free models do not answer.
- A free model does not search the web, because OpenRouter charges for that. Tick "Let the free model search the web too" if you have credit. It can always read a page whose address it gets.
- Free models come and go. If the app says that a model is not found, choose another.

**"Ollama on this computer (free, but good models need a powerful computer)"**

1. Install [Ollama](https://ollama.com/download) and start it.
2. Get a model, for example with `ollama pull gemma4:12b` in a terminal. That one takes almost 8 GB. Choose a model that can use tools, or the AI cannot look anything up.
3. Click "Check again" in the app and choose the model.

Your questions stay on your computer, unless you choose a model with "cloud" in its name. A model on an ordinary computer is slower and makes more mistakes than the services above, and it cannot search the web. It also gets less of long sources: 40,000 characters together. If Ollama runs on another computer of yours, enter that at "Address of Ollama".

The app turns off the long thinking of such models where it can, because that can take many minutes.

OpenRouter and Ollama are both new here. OpenRouter was tested with a simulated service, not with a real account, and Ollama with a small model, so check the first answers well.

### With a paid subscription

**"Claude Code on this computer (paid Claude subscription needed)"**

1. Install Claude Code. This is a separate program by Anthropic.
2. Run `claude auth login` in a terminal.
3. Click "Check again" in the app. You see the version and how you are logged in.

The app does not see your login details.

**"Codex on this computer (paid ChatGPT subscription needed, Plus or higher)"**

1. Install Codex. This is a separate program by OpenAI.
2. Run `codex login` in a terminal.
3. Click "Check again" in the app. You see the version and how you are logged in.

With the free ChatGPT plan, Codex only works in OpenAI's own app, so not here. When you reach the limit of your subscription, the app says so and stops; no API takes over. The app does not see your login details. This route is new and was tested with a simulated service, so check the first answers well.

### Pay for what you use

**"Anthropic API, with your own key (you pay for what you use)"**

Make a key at Anthropic and enter it at "Anthropic API key". You pay for what you use. API credit from your Claude subscription works with a key from the linked Console organisation.

**"OpenAI API, with the models behind ChatGPT and your own key (you pay for what you use)"**

Make a key at OpenAI and enter it at "OpenAI API key". You pay for what you use. A ChatGPT subscription is not enough: OpenAI charges for the API separately. This route is new and was tested with a simulated service, so check the first answers well.

**Claude Code and the Anthropic API together:** with "Continue via the API when a limit is reached (paid or from your credit)", the API takes over when Claude Code reaches its limit. This is off by default.

## Choosing a model

**The model decides how reliable the AI is.** For fact checks, updates and judging sources, use one of the most capable models you can get, such as Claude Opus, Claude Fable or GPT-6.3 Astra. Free, fast and small models are fine for trying things out and for simple work, but expect them to miss more and to be wrong more often. "Auto" in Copilot chooses for you, and that need not be the best model. Even the best model makes mistakes, so always open the source.

| Model | Description in the app |
|---|---|
| Claude Sonnet 5.6 | Good balance, recommended |
| Claude Opus 5.6 | More thorough, uses more |
| Claude Haiku 5.5 | Fastest and cheapest |
| Claude Fable 5.2 | Most capable, uses the most |
| GPT-6.2 Sol | Good balance, recommended |
| GPT-6.3 Astra | Most capable, uses the most |
| GPT-6.1 Terra | Cheaper |
| GPT-6 Luna | Fastest and cheapest |

You see the GPT models when you choose OpenAI, and the Claude models otherwise.

With "Another model" you enter a name yourself.

## Usage and costs

"AI usage" shows this month's usage for each route. A token is a piece of text, usually shorter than a word.

Set a limit:

- "At most tokens per round"
- "At most dollars per round"

Zero means no limit. The app checks after each page or sentence, so the last one can go slightly over. When the limit is reached, the round stops. What is finished stays.

If you choose a model from the list, the app fills in the price per million tokens. For another model you do that yourself; without a price, the limit in dollars cannot work. Prices can change, so compare them now and then with the price page of Anthropic or OpenAI. Claude Code reports an amount itself. With a subscription, that is a converted value, not a bill.

**Your Claude limit.** With Claude Code you see how much of the limit of your subscription is used, for the 5 hours and for the week, and when it starts again. It is above the pages in "Review" when the AI is part of the task, in "Outdated sentences", and in "Settings" under "AI usage". From 80% on, it is also at the bottom of the window. Looking it up uses nothing of your limit. What you use elsewhere, such as in the Claude app, counts too, but the app may only see that after a few minutes. With an API key there is no such limit, and you see nothing.

To keep usage low:

- Let ordinary rules do the work, and only use the AI for what is left.
- Lower "Searches per sentence" (0 to 10).
- Start with a small round.

## Archive links

If you ask the AI for an archive link, it looks for an existing copy in the Wayback Machine. If there is none, it has the page saved there. You don't need an account for that.

A new copy is public, even when you work in test mode. The AI can get at most ten archive links per question. The app looks up every archive link at the Internet Archive, and leaves out edits with a link that is not there.

## Writing good instructions

- Say what should happen and what should not: "Change only the introduction."
- Say what to do in case of doubt: "Change nothing if you are not sure."
- Give an example of before and after.
- Ask for one thing at a time.

The AI can sound convincing and still be wrong. Check every fact, number and quotation in the source.

## Agreements for each wiki

What you would otherwise repeat in every question, you write once in "Settings", under "AI", at "Agreements with the AI". Choose the wiki and put each agreement on a line of its own, for example:

- Do not link the names of countries.
- Write "percent" in full.
- Never change the text of a quotation.

They go along with every question about that wiki, in every part of the app, and also with an AI instruction in a task. A ✓ shows which wikis have them. Keep them short: they count as usage each time, and the AI follows a few clear agreements better than a long list. It can still make mistakes, so keep checking.

An agreement cannot give the AI more rights. It still only makes proposals, and the app still checks quotations and links.

## The rules of your wiki

You are responsible for what you publish, even if the AI proposed it. First check what your wiki allows. Many wikis have rules about AI texts.

What exactly is sent to the AI is explained in [Safety and privacy](safety-and-privacy.md#what-goes-to-whom).
