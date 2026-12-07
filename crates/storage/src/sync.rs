//! Cloud sync through a Git repository: the categories and their store listings are kept in `appforge.json` in a clone
//! under the data directory, and a sync pulls, merges, commits and pushes it with the user's own `git` and credentials.
//!
//! What stays on the machine: project folders, header image paths (machine specific), the window, the accounts and every
//! secret. Only what is the same on every machine is shared.

use crate::{Category, Settings, StoreListing};
use serde::{Deserialize, Serialize};
use std::{
  fmt, fs, io,
  path::{Path, PathBuf},
  process::Command,
};

const FILE: &str = "appforge.json";
const FORMAT_VERSION: u32 = 1;

/// The part of a listing that is the same on every machine.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct PortableListing {
  pub name: String,
  pub short_description: String,
  pub description: String,
  pub app_id: String,
}

/// The part of a category that is the same on every machine.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct PortableCategory {
  pub id: String,
  pub name: String,
  pub removed: bool,
  pub setup_done: bool,
  pub ios: PortableListing,
  pub android: PortableListing,
}

/// The content of `appforge.json`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct PortableData {
  pub version: u32,
  pub categories: Vec<PortableCategory>,
}

impl Default for PortableData {
  fn default() -> Self {
    Self { version: FORMAT_VERSION, categories: Vec::new() }
  }
}

fn portable_listing(listing: &StoreListing) -> PortableListing {
  PortableListing {
    name: listing.name.clone(),
    short_description: listing.short_description.clone(),
    description: listing.description.clone(),
    app_id: listing.app_id.clone(),
  }
}

fn apply_listing(target: &mut StoreListing, source: &PortableListing) {
  target.name = source.name.clone();
  target.short_description = source.short_description.clone();
  target.description = source.description.clone();
  target.app_id = source.app_id.clone();
}

impl PortableData {
  /// What `settings` shares.
  pub fn from_settings(settings: &Settings) -> Self {
    let categories = settings
      .categories
      .iter()
      .map(|category| PortableCategory {
        id: category.id.clone(),
        name: category.name.clone(),
        removed: category.removed,
        setup_done: category.setup_done,
        ios: portable_listing(&category.ios),
        android: portable_listing(&category.android),
      })
      .collect();
    Self { version: FORMAT_VERSION, categories }
  }

  /// Puts the shared values into `settings`: known categories are updated (their folders stay), new ones are added.
  pub fn apply_to(&self, settings: &mut Settings) {
    for shared in &self.categories {
      match settings.categories.iter_mut().find(|category| category.id == shared.id) {
        Some(category) => {
          category.name = shared.name.clone();
          category.removed = shared.removed;
          category.setup_done = shared.setup_done;
          apply_listing(&mut category.ios, &shared.ios);
          apply_listing(&mut category.android, &shared.android);
        }
        None => {
          let mut category = Category { id: shared.id.clone(), ..Default::default() };
          category.name = shared.name.clone();
          category.removed = shared.removed;
          category.setup_done = shared.setup_done;
          apply_listing(&mut category.ios, &shared.ios);
          apply_listing(&mut category.android, &shared.android);
          settings.categories.push(category);
        }
      }
    }
  }
}

/// Merges per category with the version both sides started from (`base`): a side that did not change takes the other
/// side's version, and a category both sides changed keeps the local one (the remote one stays in the Git history).
/// Returns the merged categories and how many were in conflict.
pub fn merge(base: &PortableData, remote: &PortableData, local: &PortableData) -> (PortableData, usize) {
  let find = |data: &PortableData, id: &str| data.categories.iter().find(|category| category.id == id).cloned();
  let mut ids: Vec<&str> = local.categories.iter().map(|category| category.id.as_str()).collect();
  for category in &remote.categories {
    if !ids.contains(&category.id.as_str()) {
      ids.push(&category.id);
    }
  }
  let mut conflicts = 0;
  let mut merged = Vec::new();
  for id in ids {
    let (base, remote, local) = (find(base, id), find(remote, id), find(local, id));
    let chosen = match (local, remote) {
      (Some(local), None) => local,
      (None, Some(remote)) => remote,
      (Some(local), Some(remote)) if local == remote => local,
      (Some(local), Some(remote)) if Some(&local) == base.as_ref() => remote,
      (Some(local), Some(remote)) if Some(&remote) == base.as_ref() => local,
      (Some(local), Some(_)) => {
        conflicts += 1;
        local
      }
      (None, None) => continue,
    };
    merged.push(chosen);
  }
  (PortableData { version: FORMAT_VERSION, categories: merged }, conflicts)
}

#[derive(Debug)]
pub enum SyncError {
  /// `git` is not installed or could not be started.
  GitMissing(String),
  /// A `git` command failed; the message is what it printed.
  Git(String),
  Io(String),
  /// `appforge.json` in the repository is not readable.
  BadFile(String),
}

impl fmt::Display for SyncError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::GitMissing(message) => write!(formatter, "Git could not be started: {message}"),
      Self::Git(message) => write!(formatter, "Git said: {message}"),
      Self::Io(message) => write!(formatter, "The sync folder could not be used: {message}"),
      Self::BadFile(message) => write!(formatter, "{FILE} in the repository could not be read: {message}"),
    }
  }
}

impl std::error::Error for SyncError {}

impl From<io::Error> for SyncError {
  fn from(error: io::Error) -> Self {
    Self::Io(error.to_string())
  }
}

/// What a sync did.
#[derive(Clone, Debug)]
pub struct SyncReport {
  /// The merged categories: apply them to the settings with [`PortableData::apply_to`].
  pub merged: PortableData,
  /// Categories both sides changed; the local version was kept.
  pub conflicts: usize,
  /// A new commit was made (something had changed).
  pub committed: bool,
}

/// The clone of the sync repository.
pub struct SyncRepo {
  dir: PathBuf,
  url: String,
}

impl SyncRepo {
  pub fn new(dir: PathBuf, url: &str) -> Self {
    Self { dir, url: url.trim().to_owned() }
  }

  /// The folder of the clone, next to `settings.json`.
  pub fn default_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("sync")
  }

  fn git(&self, cwd: &Path, args: &[&str]) -> Result<String, SyncError> {
    let mut command = Command::new("git");
    command.current_dir(cwd).args(args);
    // Never wait for a password in a terminal that does not exist: fail with a message instead.
    command.env("GIT_TERMINAL_PROMPT", "0");
    if std::env::var_os("GIT_SSH_COMMAND").is_none() {
      command.env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes");
    }
    let output = command.output().map_err(|error| SyncError::GitMissing(error.to_string()))?;
    if output.status.success() {
      Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
      let text = String::from_utf8_lossy(&output.stderr).trim().to_owned();
      Err(SyncError::Git(if text.is_empty() { String::from_utf8_lossy(&output.stdout).trim().to_owned() } else { text }))
    }
  }

  fn in_repo(&self, args: &[&str]) -> Result<String, SyncError> {
    self.git(&self.dir, args)
  }

  /// Clones the repository the first time and keeps its address current afterwards.
  fn ensure_clone(&self) -> Result<(), SyncError> {
    if self.dir.join(".git").exists() {
      self.in_repo(&["remote", "set-url", "origin", &self.url])?;
      return Ok(());
    }
    let parent = self.dir.parent().ok_or_else(|| SyncError::Io("no parent folder".into()))?;
    fs::create_dir_all(parent)?;
    let name = self.dir.file_name().ok_or_else(|| SyncError::Io("no folder name".into()))?.to_string_lossy().to_string();
    self.git(parent, &["clone", &self.url, &name])?;
    Ok(())
  }

  fn read_working_file(&self) -> Result<PortableData, SyncError> {
    match fs::read(self.dir.join(FILE)) {
      Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| SyncError::BadFile(error.to_string())),
      Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(PortableData::default()),
      Err(error) => Err(error.into()),
    }
  }

  /// The file as it was at `revision`, or nothing when there was none.
  fn read_at(&self, revision: &str) -> PortableData {
    self.in_repo(&["show", &format!("{revision}:{FILE}")]).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
  }

  /// Pulls what other machines pushed, merges it with `local`, commits the result and pushes it. Blocking.
  pub fn sync(&self, local: &PortableData) -> Result<SyncReport, SyncError> {
    self.ensure_clone()?;
    let base_revision = self.in_repo(&["rev-parse", "HEAD"]).ok();
    let base = base_revision.as_deref().map(|revision| self.read_at(revision)).unwrap_or_default();
    let remote_has_commits = !self.in_repo(&["ls-remote", "--heads", "origin"])?.is_empty();
    if remote_has_commits && self.in_repo(&["pull", "--ff-only", "origin", "HEAD"]).is_err() {
      if let Err(error) = self.in_repo(&["pull", "--rebase", "origin", "HEAD"]) {
        let _ = self.in_repo(&["rebase", "--abort"]);
        return Err(error);
      }
    }
    let remote = self.read_working_file()?;
    let (merged, conflicts) = merge(&base, &remote, local);
    let mut text = serde_json::to_string_pretty(&merged).map_err(|error| SyncError::BadFile(error.to_string()))?;
    text.push('\n');
    fs::write(self.dir.join(FILE), text)?;
    let committed = if self.in_repo(&["status", "--porcelain"])?.is_empty() {
      false
    } else {
      self.in_repo(&["add", FILE])?;
      self.in_repo(&["commit", "-m", "Sync from AppForge"])?;
      true
    };
    if committed || self.in_repo(&["status", "-sb"]).is_ok_and(|status| status.contains("ahead")) || base_revision.is_none() {
      self.in_repo(&["push", "-u", "origin", "HEAD"])?;
    }
    Ok(SyncReport { merged, conflicts, committed })
  }
}
