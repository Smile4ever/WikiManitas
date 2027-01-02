<script>
  // The line above a task: its name, the steps, and the way to other tasks.
  // `typed` is the new name while you type it, or null. `ready` is the number of pages to review.
  let { name, typed = $bindable(), step = $bindable(), total, ready, dirty, rename, overview, adding } = $props();
  function named() {
    const to = typed?.trim();
    typed = null;
    if (to && to !== name) rename(to);
  }
  function nameKey(e) {
    if (e.key === 'Escape') typed = null;
    else if (e.key !== 'Enter' || e.isComposing) return;
    e.preventDefault();
    e.stopPropagation();
    e.currentTarget.blur();
  }
  const putCursor = (el) => {
    el.focus();
    el.select();
  };
</script>

<div class="bar">
  {#if typed === null}<h2 class="title" dir="auto">
      <button title="Click to rename: {name}" onclick={() => (typed = name)}>{name}</button>
    </h2>
  {:else}<input
      class="title"
      dir="auto"
      aria-label="Name of the task"
      maxlength="200"
      bind:value={typed}
      onkeydown={nameKey}
      onblur={named}
      {@attach putCursor}
    />{/if}
  <div class="steps" role="group" aria-label="Steps">
    <button aria-current={step === 'list' ? 'step' : undefined} onclick={() => (step = 'list')}>
      1. List ({total})
    </button>
    <button aria-current={step === 'rules' ? 'step' : undefined} onclick={() => (step = 'rules')}>
      2. Edits{dirty ? ' (not saved)' : ''}
    </button>
    <button aria-current={step === 'run' ? 'step' : undefined} onclick={() => (step = 'run')}>3. Run</button>
    <button aria-current={step === 'reviewing' ? 'step' : undefined} onclick={() => (step = 'reviewing')}>
      4. Review ({ready})
    </button>
    <button aria-current={step === 'insight' ? 'step' : undefined} onclick={() => (step = 'insight')}>Insight</button>
  </div>
  <div class="right"><button onclick={overview}>All tasks</button><button onclick={adding}>New task</button></div>
</div>

<style>
  .title {
    display: flex;
    max-width: 360px;
    font-size: 16px;
  }
  h2.title {
    margin-inline-start: -9px;
  }
  .title button {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-color: transparent;
    background: none;
    padding: 5px 8px;
    font-weight: 650;
    cursor: text;
  }
  .title button:hover {
    border-color: var(--edge);
  }
  .bar input.title {
    width: 360px;
    font-weight: 650;
  }
  .right {
    display: flex;
    gap: 8px;
    margin-inline-start: auto;
  }
  .steps {
    display: flex;
    gap: 4px;
  }
  .steps button {
    background: none;
  }
  .steps button[aria-current='step'] {
    background: var(--choose);
    border-color: var(--accent);
    font-weight: 600;
  }
  /* A narrow window: the name and the task buttons on one line, the steps below. */
  @container screen (max-width: 900px) {
    .right {
      order: 1;
    }
    .steps {
      order: 2;
    }
  }
  @container screen (max-width: 600px) {
    .steps {
      width: 100%;
      gap: 2px;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .steps button {
      flex: 1 0 auto;
      padding-inline: 5px;
    }
  }
</style>
