// The signing command of Tauri while it makes the installer with the signed app in it.
// Tauri offers every program in the installer. Only the app itself was signed by SignPath: it is recognized by its
// content and replaced. The rest, such as the plugins of NSIS, is not ours to sign and stays as it is.
// node .github/signed-app.mjs <unsigned app> <signed app> <program>
import { copyFileSync, readFileSync } from 'node:fs';

const [unsigned, signed, program] = process.argv.slice(2);
if (readFileSync(program).equals(readFileSync(unsigned))) {
  copyFileSync(signed, program);
  console.log(`Signed app put in place: ${program}`);
}
