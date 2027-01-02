<script>
  // "AI, help me!": questions about the app itself. The AI has the manual, and hears on which screen you are and which message you see.
  import { untrack } from 'svelte';
  import { call } from './shared.svelte.js';
  import { tm } from './i18n.js';
  import { askIn, helpChat } from './chats.svelte.js';
  import { named } from './help.js';
  import AiChat from './AiChat.svelte';
  let { tab, message, done } = $props();
  const chat = helpChat();
  untrack(() => (chat.open = true));
  // Its button "Close" closes this panel.
  $effect(() => {
    if (!chat.open) done();
  });
  const examples = $derived([
    ...(message ? ['What does this message mean, and what can I do about it?'] : []),
    'What can I do on this screen?',
    'What should I do next?',
  ]);
  function ask(question) {
    if (chat.busy) return;
    const { wiki } = tab,
      place = { kind: tab.kind, step: tab.s.step ?? '', tab: tab.name, message };
    askIn(
      chat,
      question,
      (conversation) => call('help_ask', { wiki, chat: chat.key, question, place, conversation }),
      (turn, r) => (turn.answer = named(r.answer, tm)),
    );
  }
</script>

<div {@attach (el) => el.querySelector('textarea')?.focus()}>
  {#if !chat.turns.length}<p class="intro">
      <span>
        Ask how something works in WikiManitas. The AI has the manual and knows which screen you are on, but does not
        see what is on it.
      </span> <button type="button" onclick={done}>Close</button>
    </p>{/if}
  <AiChat {chat} wiki={tab.wiki} disabled={chat.busy} {ask} {examples} placeholder="Ask how something works" />
</div>

<style>
  .intro {
    display: flex;
    gap: 10px;
    align-items: start;
    margin: 0;
  }
  .intro span {
    flex: 1;
  }
  .intro button {
    flex: none;
    padding: 2px 10px;
    font-size: 13px;
  }
</style>
