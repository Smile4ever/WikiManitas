# Outdated sentences

**What is it for?** "The club currently has 300 members" may have been true in 2009. This part finds such sentences and has the AI suggest a better version: updated with a source, or reworded so that it stays true. It works on every wiki: choose the wiki on the start screen.

## Before you start

In "Settings", under "Outdated sentences", you choose the categories in which the app searches. At first these are Computing and Transport. "Change" on this screen takes you straight there. That is about your default wiki.

Every other wiki has its own categories and signal words. "Change" on this screen shows them. There are no categories yet, so fill those in first.

The **signal words** are there too, such as "currently", "recently" and "to date". The app always finds sentences such as "will in 2009" and "as of 2010".

The app comes with signal words and such phrases for fourteen languages: Dutch, English, German, French, Spanish, Italian, Portuguese, Polish, Swedish, Russian, Japanese, Chinese, Arabic and Indonesian. On a wiki in another language only the signal words you enter yourself count.

## Step by step

1. Click **"Search articles"**. The app searches without AI and makes a list of "Candidates". You can also search a database dump: see [Making lists](making-lists.md).
2. Click **"Make proposals"**. The AI looks at a number of sentences per round, normally ten.
3. Review each proposal: "Approve and publish", "Edit article", "Edit sentence" or "Reject".

**"Edit article"** (or B) opens the whole article in the [editor](editing-a-page.md), at the sentence. The proposal is next to it under "Points to improve": "Apply" puts it in the text, and you can change anything else in the same edit. Nothing is published until you click "Publish". After that, the proposal is under "Published".

**"Edit sentence"** only changes the proposal itself, without opening the article.

For each sentence you see:

- "Now in the article" and "Proposal"
- roughly when the sentence was added
- the AI's explanation
- the source with the quote, if the AI found one

For an updated sentence, the app looks for the quote on the source page itself. If it is there word for word, a footnote is added, with the citation template of that wiki. If not, the sentence goes to "Doubt", without a footnote.

## The lists

| List | Meaning |
|---|---|
| "To review" | ready for you |
| "Doubt" | the AI was not sure, or the source did not match |
| "Candidates" | found, but not yet looked at by the AI |
| "Conflict" | the sentence is no longer in the article in this form |
| "Approved (test)" | approved in test mode |
| "Published", "Reverted", "Rejected" | what happened to your earlier proposals |
| "Not outdated" | according to the AI the sentence is still true |

"Back to the queue" offers a sentence again. "Insight" shows for each signal word how often a proposal was good. If a word mostly leads to rejections, remove it in the settings.

## Tips

- Read the source, even if the quote is right. A quote can be taken out of context.
- Give a reason when you reject something. The AI learns from it, if that is turned on in the settings.
- Rewording a sentence so that it stays true ("In 2009 the club had 300 members") is often better than a new figure that is outdated again next year.

## What can go wrong?

- **"There are no candidates. Search the categories first."** Begin with step 1.
- **"Enter a category first."** This wiki has no categories yet. Click "Change".
- **A category does not exist or is empty.** Correct the name with "Change".
- **"This is a dump of ..."** The dump file belongs to another wiki than this tab. Choose the right file.
- **"Your bot is not approved on ... yet."** Outdated sentences count as bot edits. Confirm in the settings that your bot has permission there.
- **"Your limit per round has been reached".** See [Using AI](using-ai.md).
