# Security policy

Sekra has not been independently audited yet.

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Report them privately: open this repository's **Security** tab and choose **Report a vulnerability**.

Describe what you found, how to reproduce it and what an attacker could do with it. You will get a reply as soon as possible, and credit in the fix unless you prefer otherwise.

## Scope

In scope:

- the generator's randomness
- the vault format, encryption and key derivation (`core/`)
- the desktop app and its native-messaging host (`app/src-tauri/`)
- the browser extension (`extension/`), including filling the wrong site
- leaks of secrets through the clipboard, files, memory or the network
- anything that bypasses the lock

Out of scope: attacks that need full control of the user's computer or browser, such as malware or a malicious browser extension.
