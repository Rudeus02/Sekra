# Changelog

## 1.0.0 — 2026-12-15

First release of Sekra, a rewrite of the KeyKeeper browser prototype.

- Desktop app for macOS, Windows and Linux, written in Rust with Tauri
- Vault file encrypted with XChaCha20-Poly1305, key from Argon2id
- Password generator built from sets of one lowercase letter, one uppercase letter, one digit and one symbol
- Weak and reused password detection, password history, tags and favourites
- Auto-lock, clipboard that clears itself, master password change
- Encrypted backup export, and import from Sekra and KeyKeeper prototype backups
- Browser extension for Chromium browsers and Firefox: fill, copy, generate and save logins through the desktop app
- Install with Homebrew (macOS), Scoop (Windows) or a one-line script (Linux)
