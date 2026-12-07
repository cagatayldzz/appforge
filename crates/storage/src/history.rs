//! The version history of a product's listing: one entry each time a field gets a new value, kept in `<data dir>/history/<id>.json`.

use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

/// Where a new value came from.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HistorySource {
  /// The user saved it.
  #[default]
  Saved,
  /// It was read from the store.
  Loaded,
  /// It was sent to the store.
  Sent,
}

/// One value a field had.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct HistoryEntry {
  /// Seconds since the Unix epoch.
  pub time: u64,
  /// `ios` or `android`.
  pub platform: String,
  /// `name`, `short` or `description`.
  pub field: String,
  pub value: String,
  pub source: HistorySource,
}

/// The most entries kept for one product; the oldest go first.
pub const MAX_ENTRIES: usize = 500;

/// Adds the entries that change a field: one whose value is the same as the latest of its platform and field is skipped.
pub fn push_new(history: &mut Vec<HistoryEntry>, entries: impl IntoIterator<Item = HistoryEntry>) -> bool {
  let mut changed = false;
  for entry in entries {
    let latest = history.iter().rev().find(|old| old.platform == entry.platform && old.field == entry.field);
    if latest.is_some_and(|old| old.value == entry.value) {
      continue;
    }
    history.push(entry);
    changed = true;
  }
  if history.len() > MAX_ENTRIES {
    history.drain(..history.len() - MAX_ENTRIES);
  }
  changed
}

/// The folder of the histories.
#[derive(Clone, Debug)]
pub struct HistoryStore {
  dir: PathBuf,
}

impl HistoryStore {
  pub fn new(data_dir: &std::path::Path) -> Self {
    Self { dir: data_dir.join("history") }
  }

  fn path(&self, category: &str) -> Option<PathBuf> {
    // The id becomes a file name: only letters, digits, `-` and `_` are accepted.
    (!category.is_empty() && category.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
      .then(|| self.dir.join(format!("{category}.json")))
  }

  /// The history of a product, oldest first. A missing or unreadable file is an empty history (it is never deleted).
  pub fn load(&self, category: &str) -> Vec<HistoryEntry> {
    let Some(path) = self.path(category) else { return Vec::new() };
    fs::read(path).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default()
  }

  /// Writes the whole history through a temporary file, so a crash never leaves half a file.
  pub fn save(&self, category: &str, history: &[HistoryEntry]) -> io::Result<()> {
    let path = self.path(category).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid category id"))?;
    fs::create_dir_all(&self.dir)?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(history).map_err(io::Error::other)?)?;
    fs::rename(temporary, path)
  }
}
