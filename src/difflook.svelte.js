// How differences are shown where there is room for two columns: side by side, or the new line below the old one.
export const look = $state({ below: localStorage.getItem('diffbelow') === '1' });
export function putBelow(on) {
  look.below = on;
  localStorage.setItem('diffbelow', on ? '1' : '');
}
