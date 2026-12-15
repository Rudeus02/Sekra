//! Native-messaging host for the browser extension.
//!
//! The browser starts this executable with the extension's origin as an argument
//! and talks to it over stdin/stdout: each message is a 32-bit length in native
//! byte order followed by that many bytes of JSON. The host opens the same vault
//! file as the desktop app, so there is one vault and nothing is copied into the
//! browser. The vault stays unlocked only while the extension keeps the
//! connection open; the extension locks it after a period of inactivity.

use crate::{clip, paths};
use sekra_core::{generator, site, strength, EntryInput, GenOptions, Vault};
use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{self, Read, Write};

const MAX_MESSAGE: usize = 1 << 20;

pub fn is_native_messaging_launch() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Chromium passes "chrome-extension://<id>/"; Firefox passes the manifest path and the add-on id.
    args.iter().any(|a| a.starts_with("chrome-extension://"))
        || (args.len() >= 2 && args[0].ends_with(".json") && args[1].contains('@'))
}

fn read_message(r: &mut impl Read) -> io::Result<Option<Value>> {
    let mut len = [0u8; 4];
    match r.read_exact(&mut len) {
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
        Ok(()) => {}
    }
    let n = u32::from_ne_bytes(len) as usize;
    if n > MAX_MESSAGE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message too large"));
    }
    let mut buf = vec![0u8; n];
    r.read_exact(&mut buf)?;
    serde_json::from_slice(&buf).map(Some).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn write_message(w: &mut impl Write, v: &Value) -> io::Result<()> {
    let b = serde_json::to_vec(v)?;
    w.write_all(&(b.len() as u32).to_ne_bytes())?;
    w.write_all(&b)?;
    w.flush()
}

pub fn run() {
    let mut vault: Option<Vault> = None;
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    while let Ok(Some(msg)) = read_message(&mut input) {
        let rid = msg.get("rid").cloned().unwrap_or(Value::Null);
        let reply = match handle(&mut vault, &msg) {
            Ok(data) => json!({ "rid": rid, "ok": true, "data": data }),
            Err(e) => json!({ "rid": rid, "ok": false, "error": e }),
        };
        if write_message(&mut output, &reply).is_err() {
            break;
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Args {
    #[serde(default)]
    master: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    query: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    field: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    options: Option<GenOptions>,
    #[serde(default)]
    entry: Option<NewLogin>,
}

#[derive(Deserialize)]
struct NewLogin {
    title: String,
    username: String,
    password: String,
    url: String,
}

fn open<'a>(vault: &'a mut Option<Vault>) -> Result<&'a mut Vault, String> {
    let v = vault.as_mut().ok_or("locked")?;
    if let Err(e) = v.refresh() {
        *vault = None;
        return Err(e.to_string());
    }
    Ok(vault.as_mut().expect("checked above"))
}

fn summary(e: &sekra_core::Entry) -> Value {
    json!({ "id": e.id, "title": e.title, "username": e.username, "url": e.url, "favorite": e.favorite })
}

fn handle(vault: &mut Option<Vault>, msg: &Value) -> Result<Value, String> {
    let cmd = msg.get("cmd").and_then(Value::as_str).unwrap_or("");
    let a: Args = serde_json::from_value(msg.clone()).map_err(|e| e.to_string())?;
    let path = paths::vault_path();
    match cmd {
        "status" => Ok(json!({
            "exists": Vault::exists(&path),
            "unlocked": vault.is_some(),
            "autoLockMinutes": vault.as_ref().map(|v| v.data.settings.auto_lock_minutes),
        })),
        "unlock" => {
            let v = Vault::open(&path, &a.master).map_err(|e| e.to_string())?;
            let mins = v.data.settings.auto_lock_minutes;
            *vault = Some(v);
            Ok(json!({ "unlocked": true, "autoLockMinutes": mins }))
        }
        "lock" => {
            *vault = None;
            Ok(json!({ "unlocked": false }))
        }
        "forSite" => {
            let v = open(vault)?;
            let list: Vec<Value> =
                v.data.entries.iter().filter(|e| site::matches(&e.url, &a.url)).map(summary).collect();
            Ok(json!(list))
        }
        "search" => {
            let v = open(vault)?;
            let q = a.query.to_lowercase();
            let mut list: Vec<&sekra_core::Entry> = v
                .data
                .entries
                .iter()
                .filter(|e| {
                    q.is_empty()
                        || [&e.title, &e.username, &e.url].iter().any(|s| s.to_lowercase().contains(&q))
                        || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
                })
                .collect();
            list.sort_by(|x, y| y.favorite.cmp(&x.favorite).then_with(|| x.title.to_lowercase().cmp(&y.title.to_lowercase())));
            Ok(json!(list.into_iter().take(50).map(summary).collect::<Vec<_>>()))
        }
        "fill" => {
            let v = open(vault)?;
            let e = v.entry(&a.id).map_err(|e| e.to_string())?;
            Ok(json!({ "username": e.username, "password": e.password }))
        }
        "copy" => {
            let v = open(vault)?;
            let secs = v.data.settings.clipboard_seconds;
            let e = v.entry(&a.id).map_err(|e| e.to_string())?;
            match a.field.as_str() {
                "username" => clip::copy(&e.username, 0).map(|_| json!({ "seconds": 0 })),
                _ => clip::copy(&e.password, secs).map(|_| json!({ "seconds": secs })),
            }
        }
        "copyText" => {
            let secs = vault.as_ref().map(|v| v.data.settings.clipboard_seconds).unwrap_or(30);
            clip::copy(&a.text, secs).map(|_| json!({ "seconds": secs }))
        }
        "generate" => {
            let o = a.options.unwrap_or_default();
            let bits = generator::entropy_bits(&o);
            Ok(json!({ "password": generator::generate(&o), "bits": bits.round(), "grade": strength::grade(bits) }))
        }
        "save" => {
            let v = open(vault)?;
            let n = a.entry.ok_or("missing entry")?;
            let title = if n.title.trim().is_empty() { site::host(&n.url) } else { n.title };
            let id = v
                .upsert(&EntryInput {
                    id: None,
                    title,
                    username: n.username,
                    password: n.password,
                    url: n.url,
                    notes: String::new(),
                    tags: Vec::new(),
                    favorite: false,
                })
                .map_err(|e| e.to_string())?;
            Ok(json!({ "id": id }))
        }
        _ => Err(format!("unknown command {cmd}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framing_roundtrip() {
        let mut buf = Vec::new();
        write_message(&mut buf, &json!({"rid": 1, "cmd": "status"})).unwrap();
        let back = read_message(&mut buf.as_slice()).unwrap().unwrap();
        assert_eq!(back["cmd"], "status");
        assert!(read_message(&mut [].as_slice()).unwrap().is_none());
    }
}
