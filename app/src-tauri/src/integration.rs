//! Registers Sekra as a native-messaging host with the browsers installed on
//! this computer, so the extension can reach the vault.

use serde::Serialize;
use serde_json::json;
use std::path::PathBuf;

pub const HOST_NAME: &str = "io.github.rudeus02.sekra";
/// Fixed by the public key in extension/manifest.json.
pub const CHROMIUM_EXTENSION: &str = "chrome-extension://knbobjielcgodegliljjongdeafngdgo/";
pub const FIREFOX_EXTENSION: &str = "sekra@rudeus02.github.io";

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Browser {
    pub name: String,
    pub installed: bool,
    pub connected: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Chromium,
    Firefox,
}

/// The path browsers should start: the AppImage itself on Linux AppImage builds.
fn exe_path() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("APPIMAGE") {
        return Ok(PathBuf::from(p));
    }
    std::env::current_exe().map_err(|e| e.to_string())
}

fn manifest(kind: Kind) -> Result<String, String> {
    let path = exe_path()?;
    let mut m = json!({
        "name": HOST_NAME,
        "description": "Sekra password manager",
        "path": path.display().to_string(),
        "type": "stdio",
    });
    match kind {
        Kind::Chromium => m["allowed_origins"] = json!([CHROMIUM_EXTENSION]),
        Kind::Firefox => m["allowed_extensions"] = json!([FIREFOX_EXTENSION]),
    }
    serde_json::to_string_pretty(&m).map_err(|e| e.to_string())
}

fn manifest_points_here(file: &std::path::Path) -> bool {
    let (Ok(text), Ok(exe)) = (std::fs::read_to_string(file), exe_path()) else { return false };
    serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["path"].as_str().map(|p| PathBuf::from(p) == exe))
        .unwrap_or(false)
}

// ---------- Linux and macOS: a manifest file in each browser's folder ----------

#[cfg(not(windows))]
struct Target {
    name: &'static str,
    kind: Kind,
    /// Exists when the browser is installed for this user.
    profile: PathBuf,
    hosts: PathBuf,
}

#[cfg(target_os = "linux")]
fn targets() -> Vec<Target> {
    let cfg = dirs::config_dir().unwrap_or_default();
    let home = dirs::home_dir().unwrap_or_default();
    let chromium = |name, dir: &str| Target {
        name,
        kind: Kind::Chromium,
        profile: cfg.join(dir),
        hosts: cfg.join(dir).join("NativeMessagingHosts"),
    };
    vec![
        chromium("Google Chrome", "google-chrome"),
        chromium("Chromium", "chromium"),
        chromium("Microsoft Edge", "microsoft-edge"),
        chromium("Brave", "BraveSoftware/Brave-Browser"),
        chromium("Vivaldi", "vivaldi"),
        Target {
            name: "Firefox",
            kind: Kind::Firefox,
            profile: home.join(".mozilla"),
            hosts: home.join(".mozilla/native-messaging-hosts"),
        },
    ]
}

#[cfg(target_os = "macos")]
fn targets() -> Vec<Target> {
    let base = dirs::data_dir().unwrap_or_default(); // ~/Library/Application Support
    let chromium = |name, dir: &str| Target {
        name,
        kind: Kind::Chromium,
        profile: base.join(dir),
        hosts: base.join(dir).join("NativeMessagingHosts"),
    };
    vec![
        chromium("Google Chrome", "Google/Chrome"),
        chromium("Chromium", "Chromium"),
        chromium("Microsoft Edge", "Microsoft Edge"),
        chromium("Brave", "BraveSoftware/Brave-Browser"),
        chromium("Vivaldi", "Vivaldi"),
        Target {
            name: "Firefox",
            kind: Kind::Firefox,
            profile: base.join("Firefox"),
            hosts: base.join("Mozilla/NativeMessagingHosts"),
        },
    ]
}

#[cfg(not(windows))]
fn file_for(t: &Target) -> PathBuf {
    t.hosts.join(format!("{HOST_NAME}.json"))
}

#[cfg(not(windows))]
pub fn status() -> Vec<Browser> {
    targets()
        .iter()
        .map(|t| Browser {
            name: t.name.into(),
            installed: t.profile.is_dir(),
            connected: manifest_points_here(&file_for(t)),
        })
        .collect()
}

#[cfg(not(windows))]
pub fn install() -> Result<(), String> {
    let mut any = false;
    for t in targets().iter().filter(|t| t.profile.is_dir()) {
        std::fs::create_dir_all(&t.hosts).map_err(|e| format!("{}: {e}", t.name))?;
        std::fs::write(file_for(t), manifest(t.kind)?).map_err(|e| format!("{}: {e}", t.name))?;
        any = true;
    }
    if any {
        Ok(())
    } else {
        Err("No supported browser found".into())
    }
}

#[cfg(not(windows))]
pub fn refresh_if_installed() {
    for t in targets() {
        let f = file_for(&t);
        if f.exists() && !manifest_points_here(&f) {
            if let Ok(m) = manifest(t.kind) {
                let _ = std::fs::write(f, m);
            }
        }
    }
}

// ---------- Windows: manifest files plus registry keys ----------

#[cfg(windows)]
const REG_TARGETS: &[(&str, &str, Kind)] = &[
    ("Google Chrome", r"Software\Google\Chrome\NativeMessagingHosts", Kind::Chromium),
    ("Microsoft Edge", r"Software\Microsoft\Edge\NativeMessagingHosts", Kind::Chromium),
    ("Brave", r"Software\BraveSoftware\Brave-Browser\NativeMessagingHosts", Kind::Chromium),
    ("Firefox", r"Software\Mozilla\NativeMessagingHosts", Kind::Firefox),
];

#[cfg(windows)]
fn manifest_file(kind: Kind) -> PathBuf {
    crate::paths::data_dir().join("native-messaging").join(match kind {
        Kind::Chromium => "chromium.json",
        Kind::Firefox => "firefox.json",
    })
}

#[cfg(windows)]
pub fn status() -> Vec<Browser> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    REG_TARGETS
        .iter()
        .map(|(name, key, kind)| {
            let parent = key.trim_end_matches(r"\NativeMessagingHosts");
            let registered = hkcu
                .open_subkey(format!(r"{key}\{HOST_NAME}"))
                .and_then(|k| k.get_value::<String, _>(""))
                .map(|p| PathBuf::from(p) == manifest_file(*kind))
                .unwrap_or(false);
            Browser {
                name: (*name).into(),
                installed: hkcu.open_subkey(parent).is_ok(),
                connected: registered && manifest_points_here(&manifest_file(*kind)),
            }
        })
        .collect()
}

#[cfg(windows)]
pub fn install() -> Result<(), String> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    for kind in [Kind::Chromium, Kind::Firefox] {
        let f = manifest_file(kind);
        std::fs::create_dir_all(f.parent().expect("has parent")).map_err(|e| e.to_string())?;
        std::fs::write(&f, manifest(kind)?).map_err(|e| e.to_string())?;
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    for (_, key, kind) in REG_TARGETS {
        let (k, _) = hkcu.create_subkey(format!(r"{key}\{HOST_NAME}")).map_err(|e| e.to_string())?;
        k.set_value("", &manifest_file(*kind).display().to_string()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(windows)]
pub fn refresh_if_installed() {
    for kind in [Kind::Chromium, Kind::Firefox] {
        let f = manifest_file(kind);
        if f.exists() && !manifest_points_here(&f) {
            if let Ok(m) = manifest(kind) {
                let _ = std::fs::write(f, m);
            }
        }
    }
}
