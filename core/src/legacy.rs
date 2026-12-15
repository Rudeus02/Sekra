//! Import of backups made by the KeyKeeper browser prototype (Sekra's predecessor)
//! (PBKDF2-SHA256 + AES-256-GCM JSON files).

use crate::{vault::PastPassword, Entry, Error, Result};
use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::Deserialize;
use sha2::Sha256;
use zeroize::Zeroizing;

#[derive(Deserialize)]
struct File {
    app: String,
    v: u32,
    kdf: Kdf,
    iv: String,
    ct: String,
}

#[derive(Deserialize)]
struct Kdf {
    iter: u32,
    salt: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OldEntry {
    title: String,
    username: String,
    password: String,
    url: String,
    notes: String,
    tags: Vec<String>,
    fav: bool,
    created: i64,
    updated: i64,
    history: Vec<OldPast>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OldPast {
    p: String,
    t: i64,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OldData {
    entries: Vec<OldEntry>,
}

/// Whether these bytes look like a prototype backup.
pub fn is_legacy(bytes: &[u8]) -> bool {
    serde_json::from_slice::<File>(bytes).map(|f| (f.app == "keykeep" || f.app == "keykeeper") && f.v == 1).unwrap_or(false)
}

pub fn read_entries(bytes: &[u8], master: &str) -> Result<Vec<Entry>> {
    let f: File = serde_json::from_slice(bytes).map_err(|_| Error::Format("not a KeyKeeper prototype backup".into()))?;
    if f.v != 1 || f.kdf.iter == 0 || f.kdf.iter > 10_000_000 {
        return Err(Error::Format("unsupported backup".into()));
    }
    let d = |s: &str| B64.decode(s).map_err(|_| Error::Format("bad base64".into()));
    let salt = d(&f.kdf.salt)?;
    let iv = d(&f.iv)?;
    if iv.len() != 12 {
        return Err(Error::Format("bad iv".into()));
    }
    let ct = d(&f.ct)?;
    let mut key = Zeroizing::new([0u8; 32]);
    pbkdf2::pbkdf2_hmac::<Sha256>(master.as_bytes(), &salt, f.kdf.iter, key.as_mut());
    let plain = Zeroizing::new(
        Aes256Gcm::new(key.as_ref().into())
            .decrypt(Nonce::from_slice(&iv), Payload { msg: &ct, aad: b"keykeep-v1" })
            .map_err(|_| Error::WrongPassword)?,
    );
    let data: OldData = serde_json::from_slice(&plain).map_err(|e| Error::Format(e.to_string()))?;
    Ok(data
        .entries
        .into_iter()
        .map(|o| Entry {
            id: String::new(),
            title: o.title,
            username: o.username,
            password: o.password,
            url: o.url,
            notes: o.notes,
            tags: o.tags,
            favorite: o.fav,
            created: o.created,
            updated: o.updated,
            history: o.history.into_iter().map(|h| PastPassword { password: h.p, changed: h.t }).collect(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::OsRng, RngCore};

    /// Build a backup exactly the way the browser prototype did.
    fn make_backup(master: &str, json: &str) -> Vec<u8> {
        let mut salt = [0u8; 16];
        let mut iv = [0u8; 12];
        OsRng.fill_bytes(&mut salt);
        OsRng.fill_bytes(&mut iv);
        let mut key = [0u8; 32];
        pbkdf2::pbkdf2_hmac::<Sha256>(master.as_bytes(), &salt, 1000, &mut key);
        let ct = Aes256Gcm::new((&key).into())
            .encrypt(Nonce::from_slice(&iv), Payload { msg: json.as_bytes(), aad: b"keykeep-v1" })
            .unwrap();
        serde_json::to_vec(&serde_json::json!({
            "app": "keykeeper", "v": 1, "demo": false,
            "kdf": {"name": "PBKDF2-SHA256", "iter": 1000, "salt": B64.encode(salt)},
            "iv": B64.encode(iv), "ct": B64.encode(ct)
        }))
        .unwrap()
    }

    #[test]
    fn imports_prototype_backup() {
        let b = make_backup(
            "m",
            r#"{"entries":[{"id":"x","title":"GitHub","username":"me","password":"pw","url":"github.com","tags":["work"],"fav":true,"created":1,"updated":2,"history":[{"p":"old","t":3}]}],"settings":{"lock":5,"clip":30}}"#,
        );
        assert!(is_legacy(&b));
        assert!(matches!(read_entries(&b, "wrong"), Err(Error::WrongPassword)));
        let e = read_entries(&b, "m").unwrap();
        assert_eq!(e.len(), 1);
        assert_eq!((e[0].title.as_str(), e[0].favorite, e[0].history[0].password.as_str()), ("GitHub", true, "old"));
    }
}
