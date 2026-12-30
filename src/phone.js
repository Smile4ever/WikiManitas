// On a phone or tablet the app cannot start programs, read a dump of gigabytes or open a second window.
export const PHONE = /Android/.test(navigator.userAgent);
export const WINDOWS = /Windows/.test(navigator.userAgent);
/** For a list with the page below it, which scroll together on a narrow screen: another page starts at its top, not where you were in the last one. */
export const fromTop = (key) => (main) => {
  void key;
  const page = main.querySelector(':scope > section'), up = page ? page.getBoundingClientRect().top - main.getBoundingClientRect().top : 0;
  if (up < 0) main.scrollTop += up;
};
