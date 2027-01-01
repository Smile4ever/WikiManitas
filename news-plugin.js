// While building, `import list from '../CHANGELOG.md'` gives the newest versions of the changelog as data.
import { readFileSync } from 'node:fs';
import { versions } from './src/news.js';
/** Older ones are on GitHub. */
const KEPT = 8;
export const news = () => ({
  name: 'wikimanitas-news', enforce: 'pre',
  load(id) { return /[\\/]CHANGELOG\.md$/.test(id) ? `export default ${JSON.stringify(versions(readFileSync(id, 'utf8')).slice(0, KEPT))};` : null; },
});
