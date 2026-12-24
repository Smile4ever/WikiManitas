// Makes latest.json: where the app finds the packages of a new version, with their signatures.
// Packages that are not in the folder yet can be added later: what is in latest.json already stays.
// node .github/latest.mjs <version> <folder with the packages> <address of the release>
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [version, folder, address] = process.argv.slice(2);
// The Mac package works on both processors. The names of the systems come from tauri-plugin-updater.
const PACKAGES = [
  [/-setup\.exe$/, ['windows-x86_64']],
  [/\.AppImage$/, ['linux-x86_64']],
  [/\.app\.tar\.gz$/, ['darwin-x86_64', 'darwin-aarch64']],
];
const files = readdirSync(folder);
const platforms = existsSync('latest.json') ? JSON.parse(readFileSync('latest.json', 'utf8')).platforms : {};
for (const [pattern, systems] of PACKAGES) {
  const name = files.find((f) => pattern.test(f));
  if (!name) continue;
  if (!existsSync(join(folder, `${name}.sig`))) throw new Error(`${name} is not signed`);
  const signature = readFileSync(join(folder, `${name}.sig`), 'utf8').trim();
  for (const s of systems) platforms[s] = { signature, url: `${address}/${encodeURIComponent(name)}` };
}
writeFileSync('latest.json', JSON.stringify({ version, pub_date: new Date().toISOString(), platforms }, null, 2));
