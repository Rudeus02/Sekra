# KeyKeeper

A local-first, open-source password generator and password manager. Your vault is encrypted on your device and never leaves it: no account, no cloud, no telemetry.

> **Version 1.0.** A single HTML file that runs in any modern browser on Windows, macOS and Linux. It has not been independently audited yet. Read [Security](#security) before trusting it with important passwords, and keep backups.

## Features

- **Password generator** built from balanced sets of characters (see below), with a slider, presets (8–64) and lengths up to 128
- Colour-coded output (digits and symbols stand out), entropy in bits and an estimated offline cracking time
- Option to avoid look-alike characters (`l I 1 O 0 o |`) and an editable symbol set for sites that reject some symbols
- **Encrypted vault** with title, login, password, website, tags, notes and favourites
- Search, filters and sorting, and one-click copy of the login or password
- **Weak and reused password detection**
- History of an entry's previous passwords
- Auto-lock after inactivity, and the clipboard is cleared after a password is copied
- Changing the master password re-encrypts the vault
- Encrypted backup export and import
- A demo vault with sample entries (master password `demo`) for trying it out
- Works fully offline. A strict Content-Security-Policy blocks every network request.

## How the generator builds a password

Every password is made of sets of four characters: **one lowercase letter, one uppercase letter, one digit and one symbol**. The sets are multiplied to reach the requested length, then all characters are shuffled.

| Length | Composition |
|---|---|
| 8  | 2 sets → 2 lowercase, 2 uppercase, 2 digits, 2 symbols |
| 12 | 3 sets |
| 16 | 4 sets |
| 13 | 3 sets + 1 extra character from a random group |

Randomness comes from `crypto.getRandomValues`, using rejection sampling (no modulo bias) and a Fisher–Yates shuffle.

## Running it

1. Download `index.html` from this repository.
2. Open it in Chrome, Edge, Firefox or Safari. Nothing to install.

The vault is stored in that browser's local storage, so it belongs to one browser profile on one computer. **Use Backup regularly**, because clearing the browser's site data deletes the vault.

You can also host the file yourself (GitHub Pages, any static web server). It is the same code, and it still makes no network requests.

## Security

| What | How |
|---|---|
| Encryption | AES-256-GCM via the browser's Web Crypto API, with a new random 96-bit IV on every save |
| Key derivation | PBKDF2-HMAC-SHA256, 600,000 iterations, random 128-bit salt |
| Master password | Never stored. It cannot be recovered if you forget it. |
| Key in memory | Non-extractable `CryptoKey`, dropped when the vault locks |
| Network | None. Blocked by the Content-Security-Policy (`connect-src 'none'`). |

Known limitations of version 1.0:

- PBKDF2 is used because browsers have no built-in Argon2. The planned native version switches to **Argon2id**.
- JavaScript cannot reliably wipe secrets from memory. The native version will.
- Browser extensions with access to the page could read it. Use a clean browser profile for important vaults.

Found a vulnerability? Please see [SECURITY.md](SECURITY.md).

### Backup format

A backup is a JSON file:

```json
{
  "app": "keykeeper",
  "v": 1,
  "kdf": { "name": "PBKDF2-SHA256", "iter": 600000, "salt": "<base64>" },
  "iv": "<base64>",
  "ct": "<base64 AES-GCM ciphertext>"
}
```

## Roadmap

- [ ] Native app in **Rust + Tauri** for Windows, macOS and Linux (small binaries, low memory)
- [ ] Argon2id key derivation and XChaCha20-Poly1305, with secrets wiped from memory
- [ ] Vault as an encrypted file on disk, which you choose where to keep
- [ ] **Self-hosted server** to sync your vault between devices, end-to-end encrypted
- [ ] Import from KeePass, Bitwarden and 1Password exports
- [ ] TOTP (two-factor codes)
- [ ] Browser extension for autofill
- [ ] Ukrainian interface

## Contributing

Issues and pull requests are welcome. For anything security-related, follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

## Authors

KeyKeeper was started by the repository owner and written together with Claude (Anthropic), credited as co-author in the commit history.

## License

[MIT](LICENSE)
