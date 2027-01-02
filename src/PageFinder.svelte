<script module>
  // What each wiki has for dead links, once it is fetched.
  const known = new Map();
</script>

<script>
  import { nl, LOCALE } from './i18n.js';
  import { invoke } from '@tauri-apps/api/core';
  import { onMount, untrack } from 'svelte';
  import { shared, say, call } from './shared.svelte.js';
  import TitleInput from './TitleInput.svelte';
  // Suggests pages for someone who has no titles at hand, and adds them to `text`, one per line.
  let { wiki = '', text = $bindable(''), deadLinks = false, category = true } = $props();
  // For when Wikidata does not answer, and until it does.
  const DEAD = {
    'nl.wikipedia.org': nl('Template:Dode link'),
    'en.wikipedia.org': nl('Template:Dead link'),
    'de.wikipedia.org': nl('Template:Toter Link'),
    'fr.wikipedia.org': nl('Template:Lien brisé'),
    'es.wikipedia.org': nl('Template:Enlace roto'),
    'pt.wikipedia.org': nl('Template:Ligação inativa'),
    'ru.wikipedia.org': nl('Template:Недоступная ссылка'),
    'it.wikipedia.org': nl('Template:Collegamento interrotto'),
    'pl.wikipedia.org': nl('Template:Martwy link'),
    'sv.wikipedia.org': nl('Template:Död länk'),
    'ja.wikipedia.org': nl('Template:リンク切れ'),
    'zh.wikipedia.org': nl('Template:Dead link'),
    'ar.wikipedia.org': nl('Template:وصلة مكسورة'),
    'id.wikipedia.org': nl('Template:Pranala mati'),
  };
  const host = untrack(
    () => wiki || (URL.canParse(shared.inst?.api_url ?? '') ? new URL(shared.inst.api_url).host : ''),
  );
  // Kind, name, label of the text field, example, and whether to draw at random from what is found.
  const bare = (t) => t.slice(t.indexOf(':') + 1);
  let starts = $state.raw(untrack(() => known.get(host)) ?? {});
  const template = $derived(starts.template ?? DEAD[host]);
  /**
   * The ways to find pages: [kind, name, what the field asks, an example, whether to take them in random order].
   * @type {any[][]}
   */
  const WAYS = $derived([
    ...(deadLinks && template ? [['marked_template', `Marked with the template ${bare(template)}`, '', '', true]] : []),
    ...(deadLinks && starts.category
      ? [
          [
            'marked_category',
            starts.count
              ? `In the category ${bare(starts.category)} (${starts.count.toLocaleString(LOCALE)} pages)`
              : `In the category ${bare(starts.category)}`,
            '',
            '',
            true,
          ],
        ]
      : []),
    ...(deadLinks && starts.sites?.length
      ? [['project_sites', 'Websites with many dead links, from the WikiProject', '', '', true]]
      : []),
    ...(deadLinks && starts.pages?.length
      ? [['project_pages', 'Articles with many links, from the WikiProject', '', '', false]]
      : []),
    ...(deadLinks
      ? [
          ['external_links', 'With links to a website', 'Website', 'For example www.example.org/news', true],
          ['links', 'Linked from a wiki page, such as a work list', 'Title of the page', '', false],
        ]
      : []),
    ['random', 'Random articles', '', '', false],
    ['search', 'About a subject', 'Subject', 'For example bridges in London', false],
    ...(category ? [['category', 'From a category and its subcategories', 'Name of the category', '', true]] : []),
    ['contributions', 'Pages I edited recently', '', '', false],
    ['watchlist', 'My watchlist', '', '', true],
  ]);
  let picked = $state(null);
  const kind = $derived(
    (WAYS.find((w) => w[0] === picked) ?? WAYS.find((w) => w[0].startsWith('marked_')))?.[0] ?? 'random',
  );
  let value = $state('');
  let about = $state('');
  let site = $state('');
  // The websites under the headings of the work list.
  const parts = $derived(
    [...new Set((starts.sites ?? []).map((s) => s.part))].map((p) => [p, starts.sites.filter((s) => s.part === p)]),
  );
  onMount(async () => {
    if (!deadLinks || known.has(host)) return;
    try {
      const r = await invoke('link_starts', { wiki });
      // Without anything, there was probably no connection: ask again next time.
      if (r.template || r.category || r.project) known.set(host, r);
      starts = r;
    } catch {
      /* The other ways still work. */
    }
  });
  let count = $state(10);
  const way = $derived(WAYS.find((w) => w[0] === kind));
  function shuffle(a) {
    for (let i = a.length - 1; i > 0; i--) {
      const k = Math.floor(Math.random() * (i + 1));
      [a[i], a[k]] = [a[k], a[i]];
    }
    return a;
  }
  async function suggest(e) {
    e.preventDefault();
    if (shared.busy) return;
    shared.busy = true;
    shared.progress = null;
    say('');
    try {
      const given = { marked_template: template, marked_category: starts.category, project_sites: site }[kind] ?? value;
      const found =
        kind === 'project_pages'
          ? starts.pages
          : await invoke('list_suggest', {
              wiki,
              kind: kind === 'project_sites' ? 'external_links' : kind,
              value: given,
              about,
            });
      const have = text
        .split('\n')
        .map((t) => t.trim())
        .filter(Boolean);
      const fresh = found.filter((t) => !have.includes(t));
      const chosen = (way[4] ? shuffle(fresh) : fresh).slice(0, count);
      if (chosen.length) text = [...have, ...chosen].join('\n');
      say(
        chosen.length
          ? `${chosen.length} pages added to the list. Remove what you do not need.`
          : 'No new pages found. Try another way.',
      );
    } catch (x) {
      say(x, true);
    } finally {
      shared.busy = false;
      shared.progress = null;
    }
  }
</script>

<form onsubmit={suggest}>
  <label class="wide">
    How do you want to choose?<select
      bind:value={
        () => kind,
        (k) => {
          picked = k;
          value = '';
        }
      }
    >
      {#each WAYS as [k, n]}<option value={k}>{n}</option>{/each}
    </select>
  </label>
  {#if kind.startsWith('marked_')}<label class="wide">
      Subject (optional)<input bind:value={about} placeholder="For example bridges in London" />
    </label>{/if}
  {#if kind === 'project_sites'}<label class="wide">
      Website<select bind:value={site} required>
        <option value="">Choose a website</option>{#each parts as [part, sites]}<optgroup label={part}>
            {#each sites as s}<option value={s.site}>{s.note ? `${s.site} (${s.note})` : s.site}</option>{/each}
          </optgroup>{/each}
      </select>
    </label>{/if}
  {#if way[2]}<label class="wide">
      {way[2]}{#if kind === 'category'}<TitleInput
          bind:value
          {wiki}
          space={14}
          required
        />{:else if kind === 'links'}<TitleInput bind:value {wiki} required />{:else}<input
          bind:value
          placeholder={way[3]}
          required
        />{/if}
    </label>{/if}
  <label class="number">How many pages?<input type="number" min="1" max="500" bind:value={count} required /></label>
  <button disabled={shared.busy}>Suggest pages</button>
</form>
{#if deadLinks && (starts.project || starts.category || starts.help)}
  <p class="muted">
    About dead links on this wiki: {#each [starts.help, starts.category, starts.project].filter(Boolean) as t, i}{i
        ? ' · '
        : ''}<button type="button" class="link" onclick={() => call('open_wiki', { wiki, title: t, view: true })}>
        {t}
      </button>{/each}
  </p>
{/if}

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: end;
  }
  .wide {
    flex: 1 1 200px;
  }
  p {
    margin-top: 8px;
    font-size: 14px;
  }
  .number {
    flex: 0 1 130px;
  }
</style>
