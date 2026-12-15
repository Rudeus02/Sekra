//! Sekra core: password generation, strength estimation and the encrypted vault file.
//!
//! The desktop app and the browser-extension host both use this crate, so the
//! vault format and the generator rules live in one place.

pub mod generator;
pub mod legacy;
pub mod site;
pub mod strength;
pub mod vault;

pub use generator::{generate, GenOptions};
pub use strength::{estimate_bits, grade};
pub use vault::{Entry, EntryInput, Settings, Vault};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("wrong master password")]
    WrongPassword,
    #[error("a vault already exists at this location")]
    Exists,
    #[error("no vault found")]
    NotFound,
    #[error("entry not found")]
    NoEntry,
    #[error("the master password was changed in another window; unlock again")]
    KeyChanged,
    #[error("invalid file: {0}")]
    Format(String),
    #[error("{0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
