//! Commands the window's UI calls. Passwords leave Rust only when the user
//! reveals or edits one; copying happens here, straight to the clipboard.

use crate::{clip, integration, paths};
use sekra_core::{
    generator::{self, GenOptions},
    legacy, strength, Entry, EntryInput, Settings, Vault,
};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub struct AppState {
    vault: Mutex<Option<Vault>>,
    deleted: Mutex<Option<(usize, Entry)>>,
}

type Res<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    let s = e.to_string();
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or(s)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    exists: bool,
    unlocked: bool,
    path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryView {
    id: String,
    title: String,
    username: String,
    url: String,
    notes: String,
    tags: Vec<String>,
    favorite: bool,
    created: i64,
    updated: i64,
    has_password: bool,
    history: Vec<i64>,
    weak: bool,
    reused: bool,
    bits: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultView {
    entries: Vec<EntryView>,
    settings: Settings,
    path: String,
}

fn view(v: &Vault) -> VaultView {
    let health = v.health();
    VaultView {
        entries: v
            .data
            .entries
            .iter()
            .zip(health)
            .map(|(e, (weak, reused, bits))| EntryView {
                id: e.id.clone(),
                title: e.title.clone(),
                username: e.username.clone(),
                url: e.url.clone(),
                notes: e.notes.clone(),
                tags: e.tags.clone(),
                favorite: e.favorite,
                created: e.created,
                updated: e.updated,
                has_password: !e.password.is_empty(),
                history: e.history.iter().map(|h| h.changed).collect(),
                weak,
                reused,
                bits: bits.round(),
            })
            .collect(),
        settings: v.data.settings.clone(),
        path: v.path().display().to_string(),
    }
}

/// Run `f` on the unlocked vault after picking up changes made by the browser extension.
fn with_vault<T>(state: &AppState, f: impl FnOnce(&mut Vault) -> Res<T>) -> Res<T> {
    let mut g = state.vault.lock().map_err(err)?;
    let v = g.as_mut().ok_or("The vault is locked")?;
    if let Err(e) = v.refresh() {
        if matches!(e, sekra_core::Error::KeyChanged) {
            *g = None;
        }
        return Err(err(e));
    }
    f(v)
}

#[tauri::command]
pub fn status(state: tauri::State<AppState>) -> Status {
    let path = paths::vault_path();
    Status {
        exists: Vault::exists(&path),
        unlocked: state.vault.lock().map(|g| g.is_some()).unwrap_or(false),
        path: path.display().to_string(),
    }
}

#[tauri::command]
pub async fn create_vault(state: tauri::State<'_, AppState>, master: String) -> Res<VaultView> {
    if master.chars().count() < 8 {
        return Err("Use at least 8 characters".into());
    }
    let v = Vault::create(&paths::vault_path(), &master).map_err(err)?;
    let out = view(&v);
    *state.vault.lock().map_err(err)? = Some(v);
    Ok(out)
}

#[tauri::command]
pub async fn unlock(state: tauri::State<'_, AppState>, master: String) -> Res<VaultView> {
    let v = Vault::open(&paths::vault_path(), &master).map_err(err)?;
    let out = view(&v);
    *state.vault.lock().map_err(err)? = Some(v);
    Ok(out)
}

#[tauri::command]
pub fn lock(state: tauri::State<AppState>) {
    if let Ok(mut g) = state.vault.lock() {
        *g = None;
    }
    if let Ok(mut d) = state.deleted.lock() {
        *d = None;
    }
}

#[tauri::command]
pub fn list(state: tauri::State<AppState>) -> Res<VaultView> {
    with_vault(&state, |v| Ok(view(v)))
}

#[tauri::command]
pub fn get_secret(state: tauri::State<AppState>, id: String) -> Res<String> {
    with_vault(&state, |v| Ok(v.entry(&id).map_err(err)?.password.clone()))
}

#[tauri::command]
pub fn save_entry(state: tauri::State<AppState>, input: EntryInput) -> Res<(String, VaultView)> {
    if input.title.trim().is_empty() {
        return Err("Give the entry a title".into());
    }
    with_vault(&state, |v| {
        let id = v.upsert(&input).map_err(err)?;
        Ok((id, view(v)))
    })
}

#[tauri::command]
pub fn delete_entry(state: tauri::State<AppState>, id: String) -> Res<VaultView> {
    let (i, e) = with_vault(&state, |v| v.delete(&id).map_err(err))?;
    *state.deleted.lock().map_err(err)? = Some((i, e));
    with_vault(&state, |v| Ok(view(v)))
}

#[tauri::command]
pub fn restore_entry(state: tauri::State<AppState>) -> Res<VaultView> {
    let d = state.deleted.lock().map_err(err)?.take().ok_or("Nothing to restore")?;
    with_vault(&state, |v| {
        v.restore(d.0, d.1).map_err(err)?;
        Ok(view(v))
    })
}

#[tauri::command]
pub fn set_favorite(state: tauri::State<AppState>, id: String, favorite: bool) -> Res<VaultView> {
    with_vault(&state, |v| {
        v.set_favorite(&id, favorite).map_err(err)?;
        Ok(view(v))
    })
}

/// field: "username", "password" or "history:N". Returns seconds until the clipboard clears.
#[tauri::command]
pub fn copy_field(state: tauri::State<AppState>, id: String, field: String) -> Res<u32> {
    with_vault(&state, |v| {
        let secs = v.data.settings.clipboard_seconds;
        let e = v.entry(&id).map_err(err)?;
        match field.as_str() {
            "username" => clip::copy(&e.username, 0).map(|_| 0),
            "password" => clip::copy(&e.password, secs).map(|_| secs),
            f => {
                let n: usize = f.strip_prefix("history:").and_then(|n| n.parse().ok()).ok_or("Unknown field")?;
                let h = e.history.get(n).ok_or("Unknown field")?;
                clip::copy(&h.password, secs).map(|_| secs)
            }
        }
    })
}

#[tauri::command]
pub fn copy_text(state: tauri::State<AppState>, text: String) -> Res<u32> {
    let secs = state
        .vault
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|v| v.data.settings.clipboard_seconds))
        .unwrap_or(30);
    clip::copy(&text, secs).map(|_| secs)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Generated {
    password: String,
    bits: f64,
    grade: &'static str,
    counts: [usize; 4],
}

#[tauri::command]
pub fn generate(options: GenOptions) -> Generated {
    let password = generator::generate(&options);
    let mut counts = [0; 4];
    password.chars().for_each(|c| counts[generator::group_of(c)] += 1);
    let bits = generator::entropy_bits(&options);
    Generated { password, bits: bits.round(), grade: strength::grade(bits), counts }
}

#[derive(Serialize)]
pub struct Estimate {
    bits: f64,
    grade: &'static str,
}

#[tauri::command]
pub fn estimate(password: String) -> Estimate {
    let bits = strength::estimate_bits(&password);
    Estimate { bits: bits.round(), grade: strength::grade(bits) }
}

#[tauri::command]
pub fn update_settings(state: tauri::State<AppState>, settings: Settings) -> Res<VaultView> {
    with_vault(&state, |v| {
        v.set_settings(settings).map_err(err)?;
        Ok(view(v))
    })
}

#[tauri::command]
pub async fn change_master(state: tauri::State<'_, AppState>, current: String, new: String) -> Res<()> {
    if new.chars().count() < 8 {
        return Err("Use at least 8 characters".into());
    }
    with_vault(&state, |v| v.change_master(&current, &new).map_err(err))
}

/// The vault file is already encrypted, so a backup is a copy of it.
#[tauri::command]
pub fn export_backup(state: tauri::State<AppState>, dest: String) -> Res<()> {
    with_vault(&state, |v| std::fs::copy(v.path(), &dest).map(|_| ()).map_err(err))
}

/// Add the entries of a Sekra backup or a KeyKeeper prototype backup.
#[tauri::command]
pub async fn import_backup(state: tauri::State<'_, AppState>, src: String, master: String) -> Res<usize> {
    let path = PathBuf::from(&src);
    let bytes = std::fs::read(&path).map_err(err)?;
    let entries = if legacy::is_legacy(&bytes) {
        legacy::read_entries(&bytes, &master).map_err(err)?
    } else {
        Vault::read_entries(&path, &master).map_err(err)?
    };
    with_vault(&state, |v| v.import(entries).map_err(err))
}

#[tauri::command]
pub fn delete_vault(state: tauri::State<AppState>) -> Res<()> {
    lock(state);
    let p = paths::vault_path();
    if p.exists() {
        std::fs::remove_file(p).map_err(err)?;
    }
    Ok(())
}

#[tauri::command]
pub fn browsers() -> Vec<integration::Browser> {
    integration::status()
}

#[tauri::command]
pub fn connect_browsers() -> Res<Vec<integration::Browser>> {
    integration::install()?;
    Ok(integration::status())
}
