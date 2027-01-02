<script>
  import { followLinks, previewPage } from './preview.js';
  // Something from a talk page, as high as it is. Others wrote it, so it is closed off from the app and has no scripts.
  // `reply` gets the number of the comment whose button was clicked.
  let { html, title, reply = undefined } = $props();
  let height = $state(60);
  function fitted(frame) {
    let seen;
    const loaded = () => {
      seen?.disconnect();
      const doc = frame.contentDocument;
      if (!doc?.body) return;
      const fit = () => {
        const h = doc.documentElement.getBoundingClientRect().height;
        if (h) height = Math.ceil(h) + 2;
      };
      seen = new ResizeObserver(fit);
      seen.observe(doc.body);
      fit();
      doc.addEventListener('click', (e) => {
        const b = e.target.closest?.('button[data-reply]');
        if (b) reply?.(Number(b.dataset.reply));
      });
    };
    frame.addEventListener('load', loaded);
    return () => {
      seen?.disconnect();
      frame.removeEventListener('load', loaded);
    };
  }
</script>

<iframe
  {title}
  sandbox="allow-same-origin"
  style:height="{height}px"
  {@attach followLinks}
  {@attach fitted}
  srcdoc={previewPage(html)}
></iframe>

<style>
  iframe {
    display: block;
    width: 100%;
    border: 1px solid var(--edge);
    border-radius: 7px;
    background: #fff;
  }
</style>
