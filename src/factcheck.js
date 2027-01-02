// The ready-made fact checks for the AI. What the button says is short; the AI gets the whole instruction below.
// The labels are in Toolbar.svelte and Chat.svelte, because those are translated.

const SEARCH = `- Search the web for each claim, and look for reliable sources that are independent of the article. Never rely on your memory: it is only a reason to search. Wikipedia and copies of it prove nothing.
- Only call a claim wrong if a reliable source clearly contradicts it. Not finding a claim does not make it wrong. If something may have changed since, say of which date the source is.`;
const EDIT = `- Give an edit only for a claim that is clearly wrong: correct just that fact, and add the source that proves it as a footnote. For this instruction you may change the text for that. If good sources disagree, or if you are not sure, give no edit.`;
const REPORT = `In your answer, begin with what is wrong: what the text says, what the source says, and a link to that source. Then the claims that you could not confirm or on which sources disagree, and then in short which ones you confirmed, each with a link. End with what you did not check. If you found nothing wrong, say so, but do not say that everything is correct.`;
const make = (first, ...rules) => [first, ...rules].join('\n');

export const ARTICLE = make(
  'Fact check this article: find out on the web whether what it says is true.',
  '- Take the claims that can be checked, such as names, dates, numbers, places, records, causes and who did what. Begin with the ones that matter most or look doubtful, also when they have a footnote. No opinions and no trivial facts.',
  SEARCH,
  EDIT,
  REPORT,
);

export const NUMBERS = make(
  'Fact check the names, dates and numbers in this article, and nothing else.',
  '- Take the spelling of names, dates and years, ages, amounts, sizes, distances, results and rankings, also in the infobox and in tables. Begin with the ones that matter most or look doubtful. Also check whether they fit together, such as an age with a date of birth, or parts with a total.',
  '- For a number that changes, such as a population, look for the date it belongs to. An older number with its date is not wrong.',
  SEARCH,
  EDIT,
  REPORT,
);

export const PEOPLE = make(
  'Fact check what this article says about living people, and nothing else.',
  '- Begin with what can harm somebody: accusations, crimes, conflicts, health, private life, and negative claims without a footnote. Then positions, dates and who did what.',
  '- Make sure that a source is about this person, and not about somebody with the same name. Gossip sites, blogs and social media of others are not reliable. An accusation is not a conviction: see whether the article keeps them apart.',
  SEARCH,
  EDIT,
  '- For a harmful claim without a footnote, for which you find no reliable source, give an edit that removes just that claim, with that as the reason. Do not repeat details of private life in your answer.',
  REPORT,
);

export const QUOTES = make(
  'Check the quotations in this article, and nothing else.',
  '- Take each text between quotation marks or in a template for quotations. Read the source in its footnote, and compare word for word. Without a footnote, or if you cannot read the source, search the web for the exact words.',
  '- Say for each quotation whether the words are the same, who said or wrote them, when, and whether the context changes the meaning. A quotation that was translated cannot be the same word for word: judge its meaning, and say that it is a translation.',
  '- Collections of quotations and Wikipedia prove nothing. Never write the words of a quotation from memory.',
  '- Give an edit only if the source clearly has other words or another speaker: correct just that, with the source as a footnote. For this instruction you may change the text for that.',
  REPORT,
);

export const ITSELF = make(
  'Look for contradictions in this article. No search on the web is needed.',
  '- Compare the introduction, the infobox, the tables and the rest of the text with each other: names, dates, ages, numbers, places, order of events, and what is called the first, largest or latest.',
  '- If you can read Wikidata, compare the main facts with the item of this article too. Wikidata is not a source: a difference is only a reason to look.',
  '- Give no edit that chooses between two facts, unless a footnote that is in the article already settles it and you read that source.',
  'In your answer, quote both places for each contradiction, and say what would settle it. If you found none, say so, but do not say that everything is correct.',
);

export const OUTDATED = make(
  'Find out what is outdated in this article, and update it with a source.',
  '- Look for what can have changed since it was written: positions and who holds them, numbers, records, prices, plans and expectations, things that were still going on, and words such as now, currently, recently and will.',
  '- Search the web for how it is today. Never rely on your memory: it is only a reason to search. Wikipedia and copies of it prove nothing. Use a reliable source, and look at its date: it has to be newer than what is in the article.',
  '- Give an edit for each sentence for which you found the newer fact, with the source as a footnote. For this instruction you may change the text for that. Write it so that it does not become outdated again: with the year or date, not with now or currently. Keep what was true before if it still matters, in the past tense.',
  '- Something that was planned did not necessarily happen. If you find no source for what came of it, give no edit.',
  'In your answer, say what was outdated, what it is now and as of which date, each with a link to the source. Then what may be outdated but for which you found nothing newer. End with what you did not check.',
);

/** Only what the editor selected; the rest of the article is there to understand it. */
export const selection = (chosen) =>
  make(
    'Fact check only the part below: find out on the web whether what it says is true. Use the rest of the article only to understand it.',
    '- Take every claim in it that can be checked, one by one.',
    SEARCH,
    EDIT,
    REPORT,
    `\nThe part to check:\n"""\n${chosen}\n"""`,
  );

/** For AI chat, behind what the editor typed. There is no text open there, so an edit becomes a page to open. */
const CHAT = make(
  '',
  'How to do this fact check:',
  '- If it is about a page or a change on the wiki, read that first. Take the claims that can be checked, and begin with the ones that matter most or look doubtful.',
  SEARCH,
  '- If a claim on a page is clearly wrong, propose to open that page, with the correction and the source in the instruction. If good sources disagree, or if you are not sure, do not.',
  REPORT,
);
/** The same for what is outdated. */
const UPDATE = make(
  '',
  'How to do this:',
  '- Read the page first. Look for what can have changed since it was written, such as positions, numbers, records, plans and things that were still going on.',
  '- Search the web for how it is today, in reliable sources that are newer than the text. Never rely on your memory, and Wikipedia proves nothing. Something that was planned did not necessarily happen.',
  '- If you found newer facts, propose to open that page, with each new fact, its date and its source in the instruction.',
  'In your answer, say what is outdated, what it is now and as of which date, each with a link. Then what may be outdated but for which you found nothing newer. End with what you did not check.',
);
export const inChat = (question, outdated = false) => `${question}\n${outdated ? UPDATE : CHAT}`;
