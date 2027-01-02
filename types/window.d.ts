// What the browser does not know of, for the type checker. This file is not part of the app.
import 'svelte/elements';

declare module 'svelte/elements' {
  interface SvelteWindowAttributes {
    /** The back button of a phone. AppKeys.svelte sends it; preventDefault() says that something was closed. */
    onphoneback?: (e: CustomEvent) => void;
    /** Keys pressed in the frame of a page; `detail` says which. */
    onframekey?: (e: CustomEvent) => void;
    /** You clicked in the frame of a page. */
    onframepress?: (e: CustomEvent) => void;
    /** A link you right-clicked in a preview; `detail` is the menu for it. */
    onpreviewlink?: (e: CustomEvent) => void;
  }
}

declare global {
  interface Window {
    /** Milliseconds between two looks at the recent changes. Only the screen tests set it. */
    __liveMs?: number;
  }
}
