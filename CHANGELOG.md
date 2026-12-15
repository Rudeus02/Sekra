# Changelog

## 1.0.0 — 2026-12-15

First release.

- Password generator built from sets of one lowercase letter, one uppercase letter, one digit and one symbol, shuffled with a cryptographic random source
- Lengths from 4 to 128, presets, look-alike filter and an editable symbol set
- Entropy and offline cracking-time estimate
- Vault encrypted with AES-256-GCM, key from PBKDF2-SHA256 (600,000 iterations)
- Entries with login, password, website, tags, notes, favourites and password history
- Search, filters (favourites, weak, reused) and sorting
- Auto-lock after inactivity and automatic clipboard clearing
- Master password change, encrypted backup download and import
- Demo vault
- Strict Content-Security-Policy: no network requests at all
