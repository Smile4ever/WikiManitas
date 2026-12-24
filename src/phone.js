// On a phone or tablet the app cannot start programs, read a dump of gigabytes or open a second window.
export const PHONE = /Android/.test(navigator.userAgent);
