<script>
  import { untrack } from 'svelte';
  import { installed } from './extensions.svelte.js';
  import { frame, pageAddress, shown, withBackground } from './webext.svelte.js';
  // The backgrounds of extensions for pages, which are never in view, and the page with settings of one of them.
  const list = $derived(withBackground());
  const page = $derived(list.some((x) => x.id === shown.page?.x.id) ? shown.page : null);
  // A popup is as large as its page asks, within limits.
  const between = (n, least, most, or) => `${Math.min(Math.max(n || or, least), most)}px`;
  const size = $derived(
    page?.popup
      ? `width:${between(page.size?.[0], 200, 760, 400)};height:${between(page.size?.[1], 60, 600, 300)}`
      : null,
  );
  const open = (d) => {
    d.showModal();
  };
</script>

{#each list as x (`${x.id} ${x.version} ${installed.round}`)}
  <iframe
    hidden
    title={x.name}
    sandbox="allow-scripts allow-same-origin"
    src={pageAddress(x, x.page.background ?? '_background.html')}
    {@attach (e) => untrack(() => frame('background', [x])(e))}
  ></iframe>
{/each}
{#if page}{#key `${page.x.id} ${page.path}`}
    <dialog
      class:popup={page.popup}
      closedby={page.popup ? 'any' : null}
      aria-label={page.x.name}
      {@attach open}
      onclose={() => (shown.page = null)}
    >
      <p>
        <strong translate="no">{page.x.name}</strong><button type="button" onclick={() => (shown.page = null)}>
          Close
        </button>
      </p>
      <iframe
        title={page.x.name}
        sandbox="allow-scripts allow-same-origin allow-forms allow-modals"
        allow="clipboard-write"
        style={size}
        src={pageAddress(page.x, page.path)}
        {@attach (e) => untrack(() => frame('options', [page.x], { view: 'dialog' })(e))}
      ></iframe>
    </dialog>
  {/key}{/if}

<style>
  [hidden] {
    display: none;
  }
  dialog {
    width: min(860px, 92vw);
    height: 86vh;
    padding: 12px;
    border: 1px solid var(--edge);
    border-radius: 9px;
    background: var(--surface);
    color: inherit;
  }
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  /* Below the buttons at the top. */
  dialog.popup {
    width: auto;
    max-width: 96vw;
    height: auto;
    margin: 52px 12px auto auto;
  }
  dialog.popup:dir(rtl) {
    margin: 52px auto auto 12px;
  }
  dialog.popup iframe {
    flex: none;
    max-width: 100%;
  }
  dialog.popup::backdrop {
    background: none;
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 0.35);
  }
  p {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin: 0;
  }
  dialog iframe {
    flex: 1;
    width: 100%;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: #fff;
    color-scheme: light;
  }
</style>
