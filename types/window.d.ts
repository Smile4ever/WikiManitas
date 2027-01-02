// What the browser does not know of, for the type checker. This file is not part of the app.
import 'svelte/elements';

declare module 'svelte/elements' {
  interface SvelteWindowAttributes {
    /** The back button of a phone. App.svelte sends it; preventDefault() says that something was closed. */
    onphoneback?: (e: CustomEvent) => void;
    /** Keys pressed in the frame of a page; `detail` says which. */
    onframekey?: (e: CustomEvent) => void;
  }
}

declare global {
  interface Window {
    /** Milliseconds between two looks at the recent changes. Only the screen tests set it. */
    __liveMs?: number;
  }
}
