"""Files that the app downloads: an extension, a user script, and a new version of the app itself."""

import functools
import io
import json
import zipfile

# Does what Firepatrol does on the page of a change, and also tries to patrol without a key.
USER_SCRIPT = """// ==UserScript==
// @name        Firepatrol
// @namespace   itsafeature.org
// @version     1.0
// @description About Firepatrol
// @match       https://*/*diff=*
// @match       http://*/*diff=*
// @grant       window.close
// @grant       GM_notification
// ==/UserScript==
document.querySelector('.patrollink a')?.click();
document.addEventListener('keydown', async (e) => {
  const next = document.querySelector('#differences-nextlink'), patrol = document.querySelector('.patrollink a');
  if (e.key === 'm' && location.href.includes('diff')) {
    if (patrol) { patrol.click(); await GM.notification({ text: 'Patrolled!', timeout: 1000 }); }
    if (next) window.location.href = next; else setTimeout(() => window.close(), 200);
  }
  if (e.key === 't') { document.querySelector('.mw-thanks-thank-link')?.click(); setTimeout(() => document.querySelectorAll('.mw-thanks-thank-link')[1]?.click(), 100); }
});
"""


@functools.cache
def extension_package():
    """The file of an extension on the simulated addons.mozilla.org."""
    file = io.BytesIO()
    manifest = {
        "manifest_version": 3,
        "name": "Closer",
        "version": "1.0",
        "browser_specific_settings": {"gecko": {"id": "deletetabnorestart@hugsmile.eu"}},
        "content_scripts": [{"matches": ["<all_urls>"], "js": ["a.js"]}],
        "permissions": ["tabs"],
    }
    with zipfile.ZipFile(file, "w") as archive:
        archive.writestr("manifest.json", json.dumps(manifest))
        archive.writestr("a.js", "")
    return file.getvalue()


# The versions of the app that are out, the newest last.
RELEASES = ["0.0.1"]
# A package of version 9.9.9, signed with a key that was made for this test and thrown away.
PACKAGE = "A new version of WikiManitas, only for the test.\n"
SIGNATURE = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUaDlmUmxyOGFudVRINDk1R3VoTjhhMXZBSndUMXh6VVV6V2FnREZZdzkxR1VJcHNJYWk5cE9OL3ZEYUJ6ZXRRTGZ6bWtvcWRKRktyTmZLeHp4TXVGSmt6eS91L2pSdndvPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MTIwODkzCWZpbGU6bmV3LmJpbgl2ZXJzaW9uOjkuOS45CkxUYTVQc0FKVHF1d3BFY3VrYU5aS0kzYUFLSFJic1pUSFZiK3JnOWVkL08xWFFMaGdiRC9USGNXbGJqMU1scXQ0U2dhaG1uUVBvVDZJQlNwQUgxbUJBPT0K"
