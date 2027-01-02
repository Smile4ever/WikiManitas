<script>
  import { asis } from './i18n.js';
  // Characters that are not on every keyboard, and markup around what is selected.
  let { put, around, lines, chosen, close } = $props();
  const SIGNS = asis(
    '– — … · • × − ± ≈ ° ′ ″ ½ ¼ ¾ ² ³ € £ § † „ « » á à â ä ã å æ ç é è ê ë í ì î ï ñ ó ò ô ö õ ø œ ß ú ù û ü ý ÿ š ž č ć ł',
  ).split(' ');
  const PAIRS = [
    ['“', '”'],
    ['‘', '’'],
    ['<!-- ', ' -->'],
    ['<nowiki>', '</nowiki>'],
    ['<s>', '</s>'],
    ['<sup>', '</sup>'],
    ['<sub>', '</sub>'],
    ['<small>', '</small>'],
    ['<blockquote>', '</blockquote>'],
  ];
  // Pieces of text you use often. They belong to this computer.
  let own = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem('snippets') ?? '[]');
      } catch {
        return [];
      }
    })(),
  );
  const keep = () => localStorage.setItem('snippets', JSON.stringify(own));
  function add() {
    const t = chosen();
    if (t.trim() && !own.includes(t)) {
      own.push(t);
      keep();
    }
  }
  // The text keeps the cursor.
  const stay = (e) => e.preventDefault();
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="signs" onpointerdown={stay} translate="no">
  <span>
    {#each SIGNS as s}<button onclick={() => put(s)}>{s}</button>{/each}<button onclick={() => put(asis('&nbsp;'))}>
      {asis('&nbsp;')}
    </button>
  </span>
  <span>
    <button title={asis('~~~~')} onclick={() => put(asis('~~~~'))} translate="yes">Signature</button><button
      onclick={() => lines('*')}
      translate="yes"
      title="List"
    >
      *
    </button><button onclick={() => lines('#')} translate="yes" title="Numbered list">
      #
    </button>{#each PAIRS as p}<button onclick={() => around(p)}>{p[0].trim()} {p[1].trim()}</button>{/each}<button
      class="close"
      translate="yes"
      onclick={close}
    >
      Close
    </button>
  </span>
  <span>
    {#each own as t, i}<span class="own">
        <button title={t} onclick={() => put(t)}>{t.length > 30 ? `${t.slice(0, 29)}…` : t}</button><button
          translate="yes"
          aria-label="Remove this piece of text"
          title="Remove this piece of text"
          onclick={() => {
            own.splice(i, 1);
            keep();
          }}
        >
          ×
        </button>
      </span>{/each}<button translate="yes" onclick={add}>Keep the selected text here</button>
  </span>
</div>

<style>
  .signs {
    flex: none;
    margin-top: 10px;
    padding: 8px 10px;
    display: grid;
    gap: 6px;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: var(--calm);
    font-size: 14px;
    max-height: 30vh;
    overflow-y: auto;
  }
  span {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .own {
    gap: 0;
  }
  button {
    padding: 2px 8px;
    min-width: 30px;
  }
  .close {
    margin-inline-start: auto;
  }
</style>
