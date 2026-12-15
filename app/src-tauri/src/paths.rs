use std::path::PathBuf;

/// Folder for Sekra's own files:
/// Linux `~/.local/share/Sekra`, macOS `~/Library/Application Support/Sekra`,
/// Windows `%APPDATA%\Sekra`.
pub fn data_dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("Sekra")
}

pub fn vault_path() -> PathBuf {
    data_dir().join("vault.sekra")
}
