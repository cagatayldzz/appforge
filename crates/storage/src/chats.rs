//! The AI chat history: one JSON file per conversation in `<data dir>/chats`.

use serde::{Deserialize, Serialize};
use std::{
  fs, io,
  path::{Path, PathBuf},
  time::{SystemTime, UNIX_EPOCH},
};

/// One message of a conversation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ChatEntry {
  pub from_user: bool,
  pub text: String,
}

/// A saved conversation.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct ChatRecord {
  pub id: String,
  pub title: String,
  /// Seconds since the Unix epoch.
  pub created: u64,
  pub updated: u64,
  pub messages: Vec<ChatEntry>,
}

impl ChatRecord {
  /// A new, empty conversation.
  pub fn new() -> Self {
    let now = now();
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_nanos());
    Self { id: format!("{nanos:x}"), created: now, updated: now, ..Self::default() }
  }

  /// Adds a message; the first one of the user names the conversation.
  pub fn push(&mut self, from_user: bool, text: &str) {
    if self.title.is_empty() && from_user {
      self.title = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    }
    self.messages.push(ChatEntry { from_user, text: text.to_owned() });
    self.updated = now();
  }
}

fn now() -> u64 {
  SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

/// The folder of the saved conversations.
#[derive(Clone, Debug)]
pub struct ChatStore {
  dir: PathBuf,
}

impl ChatStore {
  pub fn new(data_dir: &Path) -> Self {
    Self { dir: data_dir.join("chats") }
  }

  fn path(&self, id: &str) -> Option<PathBuf> {
    // The id becomes a file name: only what `ChatRecord::new` produces is accepted.
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric())).then(|| self.dir.join(format!("{id}.json")))
  }

  /// Writes the conversation (through a temporary file, so a crash never leaves half a file).
  pub fn save(&self, record: &ChatRecord) -> io::Result<()> {
    let path = self.path(&record.id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid chat id"))?;
    fs::create_dir_all(&self.dir)?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(record).map_err(io::Error::other)?)?;
    fs::rename(temporary, path)
  }

  pub fn load(&self, id: &str) -> io::Result<ChatRecord> {
    let path = self.path(id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid chat id"))?;
    serde_json::from_slice(&fs::read(path)?).map_err(io::Error::other)
  }

  pub fn delete(&self, id: &str) -> io::Result<()> {
    match self.path(id) {
      Some(path) => fs::remove_file(path),
      None => Ok(()),
    }
  }

  /// Every readable conversation, the most recently updated first. A file that cannot be read is skipped, never deleted.
  pub fn list(&self) -> Vec<ChatRecord> {
    let Ok(entries) = fs::read_dir(&self.dir) else { return Vec::new() };
    let mut records: Vec<ChatRecord> = entries
      .filter_map(Result::ok)
      .filter(|entry| entry.path().extension().is_some_and(|extension| extension == "json"))
      .filter_map(|entry| serde_json::from_slice(&fs::read(entry.path()).ok()?).ok())
      .collect();
    records.sort_by(|a, b| b.updated.cmp(&a.updated).then_with(|| b.id.cmp(&a.id)));
    records
  }
}
