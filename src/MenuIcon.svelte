<script module>
  // Drawn in 16 by 16, in the colour of the text.
  const SHAPES = {
    settings:
      'M5.9 8a2.1 2.1 0 1 0 4.2 0a2.1 2.1 0 1 0-4.2 0M8 1.6v1.8M8 12.6v1.8M1.6 8h1.8M12.6 8h1.8M3.5 3.5l1.2 1.2M11.3 11.3l1.2 1.2M12.5 3.5l-1.2 1.2M4.7 11.3l-1.2 1.2M3.4 8a4.6 4.6 0 1 0 9.2 0a4.6 4.6 0 1 0-9.2 0',
    off: 'M8 2v5.5M4.6 4.2a5.2 5.2 0 1 0 6.8 0',
    remove: 'M2.5 8a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0M5.5 8h5',
    customize: 'M3 13l.7-2.9L10.9 2.9a1.3 1.3 0 0 1 1.9 0l.3.3a1.3 1.3 0 0 1 0 1.9L5.9 12.3zM9.5 4.3l2.2 2.2',
    side: 'M2 3.5h12v9H2zM6 3.5v9',
    top: 'M2 3.5h12v9H2zM2 6.5h12',
  };
</script>

<script>
  /** The picture in front of what the app itself has in the menu of the bar: a key of SHAPES. */
  let { name } = $props();
</script>

<svg
  viewBox="0 0 16 16"
  width="16"
  height="16"
  fill="none"
  stroke="currentColor"
  stroke-width="1.4"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={SHAPES[name]} />
</svg>

<style>
  svg {
    flex: none;
  }
</style>
