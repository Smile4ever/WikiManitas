# Security

## Reporting a vulnerability

Please don't put the details in a public issue. On GitHub, open the *Security* tab of this repository and choose *Report a vulnerability*. If that button isn't there, open an issue that only says you found a security problem, and you will hear where to send the details.

Only the newest release gets fixes.

## How WikiManitas protects you

- Passwords, API keys and login permissions are kept in the credential store of your system (Windows Credential Manager, macOS Keychain, Secret Service on Linux), never in the database, a backup or the log.
- Logging in through the browser uses OAuth 2 with PKCE and refuses answers that don't belong to your own attempt.
- What you send to a wiki only follows redirects within the same site or between Wikimedia wikis, and never from https to http.
- Previews of pages have no scripts. The window itself never leaves the app: websites open in your browser.
- Addresses that come from an article or from the AI are only fetched when they are on the public internet, not in your own network.
- The AI proposes; it can't publish, read files or start programs.
- Programs and modules from an imported file or a backup by somebody else are left out or switched off until you turn them on yourself.
- Downloads: every release has a file `SHA256SUMS`, to check that a package arrived unchanged.

A program or module that you turn on in a task runs with the same rights as you. Only use one that you trust.
