# Using AI

AI is never required. Almost everything in WikiManitas works without it. The AI makes proposals; it cannot publish, read files or start programs.

- [Where can you use it?](#where-can-you-use-it)
- [Choosing a route](#choosing-a-route)
- [Choosing a model](#choosing-a-model)
- [Usage and costs](#usage-and-costs)
- [Archive links](#archive-links)
- [Writing good instructions](#writing-good-instructions)
- [The rules of your wiki](#the-rules-of-your-wiki)

## Where can you use it?

| Part | What the AI does |
|---|---|
| Bot edits | carry out an instruction on each page, choose a meaning for links to disambiguation pages, estimate the risks of rules |
| Fighting vandalism | judge and explain a change |
| Editing a single page | answer questions and propose edits |
| Assessing articles | look for more points to improve |
| New article, translating | find sources, write a draft or translate |
| Wikidata | propose descriptions |
| Outdated sentences | propose a sentence that is up to date or does not go out of date |

The AI only starts when you click.

## Choosing a route

Set this in "Settings", under "AI".

**"Claude Code on this computer, with your own login"**

1. Install Claude Code. This is a separate program by Anthropic.
2. Run `claude auth login` in a terminal.
3. Click "Check again" in the app. You see the version and how you are logged in.

The app finds the program by itself. If it doesn't, fill in "Path to Claude Code". The app does not see your login details.

**"Anthropic API, with your own key or API credit"**

Make a key at Anthropic and enter it at "Anthropic API key". You pay for what you use. API credit from your Claude subscription works with a key from the linked Console organisation.

**"OpenAI API, with the models behind ChatGPT and your own key"**

Make a key at OpenAI and enter it at "OpenAI API key". You pay for what you use. A ChatGPT subscription is not enough: OpenAI charges for the API separately. This route is new and was tested with a simulated service, so check the first answers well.

**Claude Code and the Anthropic API together:** with "Continue via the API when a limit is reached (paid or from your credit)", the API takes over when Claude Code reaches its limit. This is off by default.

## Choosing a model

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

To keep usage low:

- Let ordinary rules do the work, and only use the AI for what is left.
- Lower "Searches per sentence" (0 to 10).
- Start with a small round.

## Archive links

If you ask the AI for an archive link, it looks for an existing copy in the Wayback Machine. To have a page saved that has no copy yet, you need keys:

1. In "Settings", under "AI", click "Get your keys on archive.org".
2. Copy them to "Access key" and "Secret key" and click "Save".

A new copy is public, even when you work in test mode. The AI can get at most ten archive links per question. The app leaves out any archive link that does not come from the Internet Archive.

## Writing good instructions

- Say what should happen and what should not: "Change only the introduction."
- Say what to do in case of doubt: "Change nothing if you are not sure."
- Give an example of before and after.
- Ask for one thing at a time.

The AI can sound convincing and still be wrong. Check every fact, number and quotation in the source.

## The rules of your wiki

You are responsible for what you publish, even if the AI proposed it. First check what your wiki allows. The Dutch Wikipedia has no consensus on AI texts; see `Wikipedia:AI en Wikipedia` there.

What exactly is sent to the AI is explained in [Safety and privacy](safety-and-privacy.md#what-goes-to-whom).
