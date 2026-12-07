//! Persistent state for AppForge: `settings.json` under `~/Library/Application Support/AppForge`
//! and secrets (the App Store Connect and Google Play keys) in the macOS Keychain.

mod dev_secrets;
mod paths;
mod secrets;
mod settings;

pub use dev_secrets::FileSecrets;
pub use paths::data_dir;
pub use secrets::{Keychain, MemorySecrets, SecretError, SecretKey, SecretStore};
pub use settings::{AiSettings, AppleAccount, Category, GoogleAccount, Language, Settings, StoreListing, WindowMode, WindowState};
