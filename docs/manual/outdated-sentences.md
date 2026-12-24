# Outdated sentences

**What is it for?** "The club currently has 300 members" may have been true in 2009. This part finds such sentences and has the AI suggest a better version: updated with a source, or reworded so that it stays true. It only works on your default wiki.

## Before you start

In "Settings", under "Outdated sentences", you choose the categories in which the app searches. At first these are Informatica (computer science) and Mobiliteit (mobility). "Change" on this screen takes you straight there.

The **signal words** are there too, such as "momenteel" (currently), "onlangs" (recently) and "tot op heden" (to date). The app always finds sentences such as "zal in 2009" (will in 2009) and "anno 2010" (as of 2010).

## Step by step

1. Click **"Search articles"**. The app searches without AI and makes a list of "Candidates". You can also search a database dump: see [Making lists](making-lists.md).
2. Click **"Make proposals"**. The AI looks at a number of sentences per round, normally ten.
3. Review each proposal: "Approve and publish", "Edit" or "Reject".

For each sentence you see:

- "Now in the article" and "Proposal"
- roughly when the sentence was added
- the AI's explanation
- the source with the quote, if the AI found one

For an updated sentence, the app looks for the quote on the source page itself. If it is there word for word, a footnote is added. If not, the sentence goes to "Doubt", without a footnote.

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
- **A category does not exist or is empty.** Correct the name in the settings.
- **"Your limit per round has been reached".** See [Using AI](using-ai.md).
