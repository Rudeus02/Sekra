<p align="center"><img src="app/src-tauri/icons/128x128.png" width="72" alt=""></p>

<h1 align="center">Sekra</h1>

<p align="center">A minimal, local-first password manager. Your vault is an encrypted file on your own computer.<br>No account, no cloud, no telemetry.</p>

---

- **Desktop app** for macOS, Windows and Linux, written in Rust with [Tauri](https://tauri.app)
- **Browser extension** for Chrome, Edge, Brave, Vivaldi and Firefox: fill and save logins from the same vault
- **Password generator** built from balanced sets of characters
- Weak and reused password detection, password history, auto-lock, clipboard that clears itself

## Install

### macOS — Homebrew

```sh
brew tap rudeus02/sekra https://github.com/Rudeus02/Sekra
brew install --cask sekra
```

### Windows — Scoop

```powershell
scoop bucket add sekra https://github.com/Rudeus02/Sekra
scoop install sekra
```

### Linux — one line

```sh
curl -fsSL https://raw.githubusercontent.com/Rudeus02/Sekra/main/install.sh | sh
```

Or download an installer (`.dmg`, `.exe`, `.msi`, `.deb`, `.rpm`, `.AppImage`) from [Releases](https://github.com/Rudeus02/Sekra/releases/latest).

> The builds are not code-signed yet. On macOS the Homebrew cask clears the quarantine flag for you; if you install the `.dmg` by hand, right-click the app and choose **Open** the first time. On Windows, SmartScreen may ask you to confirm.

### Browser extension

1. Download `Sekra_<version>_extension.zip` from [Releases](https://github.com/Rudeus02/Sekra/releases/latest) and unzip it.
2. **Chrome / Edge / Brave / Vivaldi:** open `chrome://extensions`, turn on **Developer mode**, click **Load unpacked** and pick the unzipped folder.
   **Firefox:** open `about:debugging#/runtime/this-firefox` and click **Load Temporary Add-on…** (store listings are planned).
3. In the Sekra app, open **Settings → Browser extension → Connect**, then restart the browser.

Shortcut: <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>K</kbd> opens the extension.

## How the generator builds a password

Every password is made of sets of four characters: **one lowercase letter, one uppercase letter, one digit and one symbol**. The sets repeat to reach the length, then everything is shuffled.

| Length | Composition |
|---|---|
| 12 | 3 sets |
| 16 | 4 sets |
| 13 | 3 sets + 1 character from a random group |

Randomness comes from the operating system's cryptographic generator, with unbiased sampling. Options: length 4–128, avoid look-alike characters, choose which symbols are allowed.

## Security

| | |
|---|---|
| Encryption | XChaCha20-Poly1305, new random 192-bit nonce on every save |
| Key derivation | Argon2id, 64 MiB memory, 3 passes, random 128-bit salt |
| Integrity | The key-derivation parameters are authenticated with the ciphertext |
| Master password | Never stored; it cannot be recovered |
| Memory | Keys and entries are wiped from memory when the vault locks (best effort) |
| Network | The app makes no network requests. Its content-security policy blocks them. |
| Saving | Atomic writes; the vault file is readable only by your user on macOS and Linux |

The browser extension talks to the desktop app through [native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging): there is one vault, and the extension never keeps a copy of your passwords. The vault stays unlocked for the extension only while its connection is open, and locks after the same inactivity time as the app.

Sekra has not been independently audited. See [SECURITY.md](SECURITY.md) to report a vulnerability.

### Where the vault lives

| System | Path |
|---|---|
| macOS | `~/Library/Application Support/Sekra/vault.sekra` |
| Windows | `%APPDATA%\Sekra\vault.sekra` |
| Linux | `~/.local/share/Sekra/vault.sekra` |

**Settings → Backup → Export** copies this file. It stays encrypted with your master password, so it is safe to keep on a USB drive or in cloud storage.

## Project layout

```
core/            Rust library: generator, strength estimate, vault format (with tests)
app/src-tauri/   Desktop app and the browser-extension host (same executable)
app/ui/          The app's interface (HTML, CSS, JavaScript)
extension/       Browser extension (Manifest V3, Chromium and Firefox)
Casks/, bucket/  Homebrew cask and Scoop manifest, updated by the release workflow
```

## Building from source

Requirements: [Rust](https://rustup.rs), Node.js 18+, and on Linux the [Tauri system packages](https://tauri.app/start/prerequisites/).

```sh
cargo test --workspace           # run the tests
npm install --prefix app         # Tauri CLI
cd app && npx tauri dev          # run the app
cd app && npx tauri build        # build installers
```

Open `app/ui/index.html` in a browser to see the interface with sample data (master password `demo`).

## Roadmap

- Self-hosted sync server, end-to-end encrypted
- Import from KeePass, Bitwarden and 1Password exports
- TOTP two-factor codes
- Chrome Web Store and Firefox Add-ons listings, signed and notarized builds
- Ukrainian interface

## Authors

Sekra is developed by [Rudeus02](https://github.com/Rudeus02), with Claude (Anthropic) as co-author.

## License

[MIT](LICENSE)
