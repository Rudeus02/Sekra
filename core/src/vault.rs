//! The encrypted vault file.
//!
//! Format (JSON):
//! ```json
//! { "app": "sekra", "v": 1,
//!   "kdf": { "name": "argon2id", "mCost": 65536, "tCost": 3, "pCost": 1, "salt": "<b64>" },
//!   "nonce": "<b64, 24 bytes>", "ct": "<b64 XChaCha20-Poly1305 ciphertext>" }
//! ```
//! The KDF parameters are bound to the ciphertext as associated data, so they
//! cannot be swapped without breaking decryption. Every save uses a new random
//! nonce and replaces the file atomically.

use crate::{generator, now_ms, strength, Error, Result};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    XChaCha20Poly1305, XNonce,
};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

const APP: &str = "sekra";
const VERSION: u32 = 1;
const HISTORY_LIMIT: usize = 10;
/// Refuse files that ask for more than 1 GiB of memory for key derivation.
const MAX_M_COST: u32 = 1 << 20;

#[derive(Debug, Clone, Default, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct PastPassword {
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub changed: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub created: i64,
    #[serde(default)]
    pub updated: i64,
    #[serde(default)]
    pub history: Vec<PastPassword>,
}

/// What the user edits. `id: None` creates a new entry.
#[derive(Debug, Clone, Default, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct EntryInput {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub auto_lock_minutes: u32,
    pub clipboard_seconds: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { auto_lock_minutes: 5, clipboard_seconds: 30 }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultData {
    #[serde(default)]
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub created: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KdfParams {
    pub name: String,
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub salt: String,
}

impl KdfParams {
    /// Argon2id with 64 MiB of memory and 3 passes, and a fresh random salt.
    pub fn recommended() -> Self {
        Self::with_cost(64 * 1024, 3, 1)
    }

    pub fn with_cost(m_cost: u32, t_cost: u32, p_cost: u32) -> Self {
        let mut salt = [0u8; 16];
        OsRng.fill_bytes(&mut salt);
        Self { name: "argon2id".into(), m_cost, t_cost, p_cost, salt: B64.encode(salt) }
    }

    fn aad(&self) -> Vec<u8> {
        format!("{APP}/v{VERSION}/{}/{}/{}/{}/{}", self.name, self.m_cost, self.t_cost, self.p_cost, self.salt)
            .into_bytes()
    }
}

#[derive(Serialize, Deserialize)]
struct VaultFile {
    app: String,
    v: u32,
    kdf: KdfParams,
    nonce: String,
    ct: String,
}

type Key = Zeroizing<[u8; 32]>;

fn b64d(s: &str) -> Result<Vec<u8>> {
    B64.decode(s).map_err(|_| Error::Format("bad base64".into()))
}

fn derive(master: &str, kdf: &KdfParams) -> Result<Key> {
    if kdf.name != "argon2id" {
        return Err(Error::Format(format!("unsupported key derivation {}", kdf.name)));
    }
    if kdf.m_cost > MAX_M_COST {
        return Err(Error::Format("key derivation memory cost too high".into()));
    }
    let salt = b64d(&kdf.salt)?;
    let params = Params::new(kdf.m_cost, kdf.t_cost, kdf.p_cost, Some(32))
        .map_err(|e| Error::Format(e.to_string()))?;
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(master.as_bytes(), &salt, key.as_mut())
        .map_err(|e| Error::Format(e.to_string()))?;
    Ok(key)
}

fn parse_file(bytes: &[u8]) -> Result<VaultFile> {
    let f: VaultFile = serde_json::from_slice(bytes).map_err(|_| Error::Format("not a Sekra vault".into()))?;
    if f.app != APP || f.v != VERSION {
        return Err(Error::Format("not a Sekra vault".into()));
    }
    Ok(f)
}

fn decrypt(key: &Key, f: &VaultFile) -> Result<VaultData> {
    let nonce = b64d(&f.nonce)?;
    if nonce.len() != 24 {
        return Err(Error::Format("bad nonce".into()));
    }
    let ct = b64d(&f.ct)?;
    let aad = f.kdf.aad();
    let plain = Zeroizing::new(
        XChaCha20Poly1305::new(key.as_ref().into())
            .decrypt(XNonce::from_slice(&nonce), Payload { msg: &ct, aad: &aad })
            .map_err(|_| Error::WrongPassword)?,
    );
    serde_json::from_slice(&plain).map_err(|e| Error::Format(e.to_string()))
}

fn random_id() -> String {
    let mut b = [0u8; 12];
    OsRng.fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Modification time and size, used to notice saves made by another process
/// (the desktop app and the browser-extension host share the file).
type Stamp = Option<(SystemTime, u64)>;

fn stamp(path: &Path) -> Stamp {
    fs::metadata(path).ok().and_then(|m| Some((m.modified().ok()?, m.len())))
}

pub struct Vault {
    path: PathBuf,
    key: Key,
    kdf: KdfParams,
    stamp: Stamp,
    pub data: VaultData,
}

impl Vault {
    pub fn exists(path: &Path) -> bool {
        path.is_file()
    }

    pub fn create(path: &Path, master: &str) -> Result<Self> {
        Self::create_with(path, master, KdfParams::recommended())
    }

    pub fn create_with(path: &Path, master: &str, kdf: KdfParams) -> Result<Self> {
        if path.exists() {
            return Err(Error::Exists);
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let key = derive(master, &kdf)?;
        let mut v = Self {
            path: path.to_path_buf(),
            key,
            kdf,
            stamp: None,
            data: VaultData { entries: Vec::new(), settings: Settings::default(), created: now_ms() },
        };
        v.save()?;
        Ok(v)
    }

    pub fn open(path: &Path, master: &str) -> Result<Self> {
        let bytes = fs::read(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Error::NotFound,
            _ => Error::Io(e),
        })?;
        let f = parse_file(&bytes)?;
        let key = derive(master, &f.kdf)?;
        let data = decrypt(&key, &f)?;
        Ok(Self { path: path.to_path_buf(), key, kdf: f.kdf, stamp: stamp(path), data })
    }

    /// Read the entries of another vault file, such as a backup.
    pub fn read_entries(path: &Path, master: &str) -> Result<Vec<Entry>> {
        Ok(std::mem::take(&mut Self::open(path, master)?.data.entries))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn kdf(&self) -> &KdfParams {
        &self.kdf
    }

    /// Reload if another process saved the file since we last read or wrote it.
    /// Returns true when the data changed.
    pub fn refresh(&mut self) -> Result<bool> {
        let now = stamp(&self.path);
        if now == self.stamp {
            return Ok(false);
        }
        let f = parse_file(&fs::read(&self.path)?)?;
        if f.kdf != self.kdf {
            return Err(Error::KeyChanged);
        }
        self.data = decrypt(&self.key, &f)?;
        self.stamp = now;
        Ok(true)
    }

    pub fn save(&mut self) -> Result<()> {
        let plain = Zeroizing::new(serde_json::to_vec(&self.data).map_err(|e| Error::Format(e.to_string()))?);
        let mut nonce = [0u8; 24];
        OsRng.fill_bytes(&mut nonce);
        let aad = self.kdf.aad();
        let ct = XChaCha20Poly1305::new(self.key.as_ref().into())
            .encrypt(XNonce::from_slice(&nonce), Payload { msg: &plain, aad: &aad })
            .map_err(|_| Error::Format("encryption failed".into()))?;
        let file = VaultFile {
            app: APP.into(),
            v: VERSION,
            kdf: self.kdf.clone(),
            nonce: B64.encode(nonce),
            ct: B64.encode(ct),
        };
        let json = serde_json::to_vec_pretty(&file).map_err(|e| Error::Format(e.to_string()))?;
        write_atomic(&self.path, &json)?;
        self.stamp = stamp(&self.path);
        Ok(())
    }

    pub fn change_master(&mut self, current: &str, new: &str) -> Result<()> {
        self.refresh()?;
        if *derive(current, &self.kdf)? != *self.key {
            return Err(Error::WrongPassword);
        }
        let kdf = KdfParams::with_cost(self.kdf.m_cost, self.kdf.t_cost, self.kdf.p_cost);
        self.key = derive(new, &kdf)?;
        self.kdf = kdf;
        self.save()
    }

    pub fn entry(&self, id: &str) -> Result<&Entry> {
        self.data.entries.iter().find(|e| e.id == id).ok_or(Error::NoEntry)
    }

    /// Create or update an entry. A changed password moves the old one into history.
    pub fn upsert(&mut self, input: &EntryInput) -> Result<String> {
        self.refresh()?;
        let now = now_ms();
        let tags: Vec<String> = input.tags.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
        let id = match &input.id {
            Some(id) => {
                let e = self.data.entries.iter_mut().find(|e| &e.id == id).ok_or(Error::NoEntry)?;
                if !e.password.is_empty() && e.password != input.password {
                    e.history.insert(0, PastPassword { password: e.password.clone(), changed: now });
                    e.history.truncate(HISTORY_LIMIT);
                }
                e.title = input.title.trim().to_string();
                e.username = input.username.trim().to_string();
                e.password = input.password.clone();
                e.url = input.url.trim().to_string();
                e.notes = input.notes.clone();
                e.tags = tags;
                e.favorite = input.favorite;
                e.updated = now;
                id.clone()
            }
            None => {
                let id = random_id();
                self.data.entries.push(Entry {
                    id: id.clone(),
                    title: input.title.trim().to_string(),
                    username: input.username.trim().to_string(),
                    password: input.password.clone(),
                    url: input.url.trim().to_string(),
                    notes: input.notes.clone(),
                    tags,
                    favorite: input.favorite,
                    created: now,
                    updated: now,
                    history: Vec::new(),
                });
                id
            }
        };
        self.save()?;
        Ok(id)
    }

    /// Remove an entry; returns it with its position so it can be restored.
    pub fn delete(&mut self, id: &str) -> Result<(usize, Entry)> {
        self.refresh()?;
        let i = self.data.entries.iter().position(|e| e.id == id).ok_or(Error::NoEntry)?;
        let e = self.data.entries.remove(i);
        self.save()?;
        Ok((i, e))
    }

    pub fn restore(&mut self, index: usize, entry: Entry) -> Result<()> {
        self.refresh()?;
        let i = index.min(self.data.entries.len());
        self.data.entries.insert(i, entry);
        self.save()
    }

    pub fn set_favorite(&mut self, id: &str, favorite: bool) -> Result<()> {
        self.refresh()?;
        let e = self.data.entries.iter_mut().find(|e| e.id == id).ok_or(Error::NoEntry)?;
        e.favorite = favorite;
        self.save()
    }

    pub fn set_settings(&mut self, s: Settings) -> Result<()> {
        self.refresh()?;
        self.data.settings = s;
        self.save()
    }

    /// Add entries from a backup. They get new ids so nothing is overwritten.
    pub fn import(&mut self, entries: Vec<Entry>) -> Result<usize> {
        self.refresh()?;
        let n = entries.len();
        for mut e in entries {
            e.id = random_id();
            self.data.entries.push(e);
        }
        self.save()?;
        Ok(n)
    }

    /// Weak and reused flags for every entry, in vault order.
    pub fn health(&self) -> Vec<(bool, bool, f64)> {
        let mut seen: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for e in &self.data.entries {
            if !e.password.is_empty() {
                *seen.entry(e.password.as_str()).or_default() += 1;
            }
        }
        self.data
            .entries
            .iter()
            .map(|e| {
                if e.password.is_empty() {
                    return (false, false, 0.0);
                }
                let bits = strength::estimate_bits(&e.password);
                (bits < strength::WEAK_BELOW, seen[e.password.as_str()] > 1, bits)
            })
            .collect()
    }
}

impl Drop for VaultData {
    fn drop(&mut self) {
        // entries zeroize themselves; clear the vector's spare capacity too
        self.entries.clear();
        self.entries.shrink_to_fit();
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("sekra.tmp");
    {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Keep the generator reachable from here for callers that only import `vault`.
pub use generator::GenOptions;

#[cfg(test)]
mod tests {
    use super::*;

    fn fast() -> KdfParams {
        KdfParams::with_cost(1024, 1, 1)
    }

    fn input(title: &str, pw: &str) -> EntryInput {
        EntryInput {
            id: None,
            title: title.into(),
            username: String::new(),
            password: pw.into(),
            url: "example.com".into(),
            notes: String::new(),
            tags: Vec::new(),
            favorite: false,
        }
    }

    #[test]
    fn create_open_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.sekra");
        let mut v = Vault::create_with(&p, "correct horse", fast()).unwrap();
        let id = v.upsert(&input("GitHub", "s3cret!A")).unwrap();
        drop(v);

        assert!(matches!(Vault::open(&p, "wrong"), Err(Error::WrongPassword)));
        let v = Vault::open(&p, "correct horse").unwrap();
        assert_eq!(v.entry(&id).unwrap().password, "s3cret!A");
        let raw = fs::read_to_string(&p).unwrap();
        assert!(!raw.contains("GitHub") && !raw.contains("s3cret"));
    }

    #[test]
    fn create_refuses_to_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.sekra");
        Vault::create_with(&p, "a", fast()).unwrap();
        assert!(matches!(Vault::create_with(&p, "b", fast()), Err(Error::Exists)));
    }

    #[test]
    fn tampering_is_detected() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.sekra");
        Vault::create_with(&p, "pw", fast()).unwrap();
        let mut f: VaultFile = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
        f.kdf.t_cost = 2; // swap a parameter: the AAD no longer matches
        fs::write(&p, serde_json::to_vec(&f).unwrap()).unwrap();
        assert!(Vault::open(&p, "pw").is_err());
    }

    #[test]
    fn history_and_delete_restore() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.sekra");
        let mut v = Vault::create_with(&p, "pw", fast()).unwrap();
        let id = v.upsert(&input("Mail", "first")).unwrap();
        let mut upd = input("Mail", "second");
        upd.id = Some(id.clone());
        v.upsert(&upd).unwrap();
        assert_eq!(v.entry(&id).unwrap().history[0].password, "first");

        let (i, e) = v.delete(&id).unwrap();
        assert!(v.entry(&id).is_err());
        v.restore(i, e).unwrap();
        assert_eq!(v.entry(&id).unwrap().password, "second");
    }

    #[test]
    fn sees_changes_from_another_process() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.sekra");
        let mut a = Vault::create_with(&p, "pw", fast()).unwrap();
        let mut b = Vault::open(&p, "pw").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        b.upsert(&input("From extension", "x")).unwrap();
        assert!(a.refresh().unwrap());
        assert_eq!(a.data.entries.len(), 1);
        // a's next write keeps b's entry
        a.upsert(&input("From app", "y")).unwrap();
        assert_eq!(Vault::open(&p, "pw").unwrap().data.entries.len(), 2);
    }

    #[test]
    fn change_master_password() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.sekra");
        let mut v = Vault::create_with(&p, "old", fast()).unwrap();
        v.upsert(&input("X", "pw")).unwrap();
        assert!(matches!(v.change_master("nope", "new"), Err(Error::WrongPassword)));
        v.change_master("old", "new").unwrap();
        assert!(Vault::open(&p, "old").is_err());
        assert_eq!(Vault::open(&p, "new").unwrap().data.entries.len(), 1);
    }

    #[test]
    fn health_flags() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.sekra");
        let mut v = Vault::create_with(&p, "pw", fast()).unwrap();
        v.upsert(&input("A", "Summer2024!")).unwrap();
        v.upsert(&input("B", "Summer2024!")).unwrap();
        v.upsert(&input("C", &generator::generate(&GenOptions::default()))).unwrap();
        let h = v.health();
        assert_eq!((h[0].0, h[0].1), (true, true));
        assert_eq!((h[2].0, h[2].1), (false, false));
    }
}
