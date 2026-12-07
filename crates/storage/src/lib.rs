//! Persistent state for AppForge: `settings.json` under `~/Library/Application Support/AppForge`
//! and secrets (the App Store Connect and Google Play keys) in the macOS Keychain.

mod chats;
mod dev_secrets;
mod history;
mod paths;
mod secrets;
mod settings;
mod sync;

pub use chats::{ChatEntry, ChatRecord, ChatStore};
pub use dev_secrets::FileSecrets;
pub use history::{push_new, HistoryEntry, HistorySource, HistoryStore, MAX_ENTRIES};
pub use paths::data_dir;
pub use secrets::{Keychain, MemorySecrets, SecretError, SecretKey, SecretStore};
pub use settings::{
  AiSettings, AppleAccount, Category, GoogleAccount, Language, ListingTab, ListingText, Settings, StoreListing, SyncSettings, ThemePreference,
  WindowMode, WindowState,
};
pub use sync::{merge, PortableCategory, PortableData, PortableListing, SyncError, SyncRepo, SyncReport};
