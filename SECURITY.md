# Security policy

KeyKeeper is an early prototype and has not been independently audited.

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Report them privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**.

Include what you found, how to reproduce it and what an attacker could do with it. You will get a reply as soon as possible, and credit in the fix unless you prefer otherwise.

## Scope

In scope: the generator's randomness, the vault encryption and key derivation, the backup format, leaks of secrets (clipboard, storage, memory, network) and anything that bypasses the lock.

Out of scope: attacks that need full control of the user's computer or browser, such as malware or a malicious browser extension.
