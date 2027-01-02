<script>
  // A conversation with the AI about the wiki itself: pages, talk pages, users and what to do next.
  import { untrack } from 'svelte';
  import { aiOn, call, say, shared } from './shared.svelte.js';
  import { NAMES, open } from './tabs.svelte.js';
  import { askIn, chatOf } from './chats.svelte.js';
  import { allowed, carryOut } from './aitasks.svelte.js';
  import { inChat } from './factcheck.js';
  import { subject } from './subject.js';
  import AiChat from './AiChat.svelte';
  import ChatList from './ChatList.svelte';
  import { hostOf } from './wiki.js';
  let { tab: given } = $props();
  // After a switch the property is the visible tab; an answer that comes late belongs to this one.
  const tab = untrack(() => given);
  if (!tab.s.chat) tab.s = { ...tab.s, chat: crypto.randomUUID() };
  const about = $derived(tab.s.about);
  const current = () => chatOf(tab.wiki, tab.s.chat, true, about ? $state.snapshot(about) : null);
  let chat = $state.raw(untrack(current));
  // The conversation can have been deleted; then the tab has no subject anymore.
  $effect(() => {
    if (chat.loaded && !chat.turns.length && !about)
      untrack(() => {
        tab.name = NAMES.chat;
        tab.s.question = undefined;
      });
  });
  // The tab is called after the first question. The whole question is there when you point at the tab.
  $effect(() => {
    const first = chat.turns[0]?.question;
    if (first && !about)
      untrack(() => {
        tab.name = subject(first);
        tab.s.question = first.slice(0, 1000);
      });
  });
  /** The old conversation stays in the list. */
  function fresh() {
    tab.s = { ...tab.s, chat: crypto.randomUUID(), question: undefined };
    chat = current();
  }
  const examples = $derived(
    about
      ? [
          `What does ${about.user} usually edit, and what do others say on the talk page?`,
          `Is this change to "${about.page}" correct?`,
          `Write a friendly message to ${about.user} about this change.`,
        ]
      : [
          'Are there new questions on my talk page? Propose answers.',
          'What was discussed on the talk page of this article:',
          'Which articles link to this page, and do they need an update:',
          'What does the guideline say about:',
        ],
  );
  /** Ready-made fact checks. They need the web. Behind the question, the AI gets how to do it. */
  const CHANGE = 'Fact check this change.',
    ARTICLE = 'Fact check this article:',
    CLAIM = 'Is this true, and which reliable source says so:',
    OUTDATED = 'What is outdated in this article:';
  const checks = $derived(shared.inst?.searches === 0 ? [] : about ? [CHANGE] : [ARTICLE, CLAIM, OUTDATED]);
  const whole = (question) =>
    question.startsWith(OUTDATED)
      ? inChat(question, true)
      : [CHANGE, ARTICLE, CLAIM].some((x) => question.startsWith(x))
        ? inChat(question)
        : question;
  function ask(question) {
    if (chat.busy) return;
    say('');
    const tasks = allowed.on;
    askIn(
      chat,
      question,
      (conversation) =>
        call('chat_ask', {
          wiki: tab.wiki,
          chat: chat.key,
          question: whole(question),
          about: about ? $state.snapshot(about) : null,
          conversation,
          tasks,
        }),
      (turn, r) => {
        turn.notes = r.notes;
        if (tasks) carryOut(tab.wiki, turn.proposals);
      },
    );
  }
</script>

{#if aiOn()}
  {#if about}<p class="about">
      About: <button
        class="link"
        dir="auto"
        onclick={() => call('open_wiki', { wiki: tab.wiki, title: about.page, diff: about.revision })}
      >
        {about.page}
      </button>, <bdi>{about.user}</bdi>
    </p>{/if}
  <AiChat
    {chat}
    wiki={tab.wiki}
    full
    {examples}
    {checks}
    disabled={chat.busy}
    {ask}
    {fresh}
    placeholder={`Ask something about ${hostOf(tab.wiki)}`}
  >
    {#key chat}<ChatList wiki={tab.wiki} />{/key}
  </AiChat>
{:else}
  <p class="about">
    AI is turned off. You can turn it on in Settings. <button class="link" onclick={() => open('settings')}>
      Settings
    </button>
  </p>
{/if}

<style>
  .about {
    padding: 9px 20px;
    border-top: 1px solid var(--edge);
    font-size: 14px;
  }
</style>
