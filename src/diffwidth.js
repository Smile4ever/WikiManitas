/** Whether a difference this wide (in pixels) has no room for two columns. It takes a bit more room to go back, so that a scroll bar that comes or goes does not make it jump. 0: not on the screen now. */
export const tooNarrow = (width, was = false) => (width ? width < (was ? 590 : 560) : was);
