// news-plugin.js turns the changelog into a list while building. This file is not part of the app.
declare module '*/CHANGELOG.md' {
  const versions: any[];
  export default versions;
}
