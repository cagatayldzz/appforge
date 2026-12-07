//! `settings.json`: language, account ids, categories with their store listings, window.

use serde::{Deserialize, Serialize};
use std::{
  fs, io,
  path::{Path, PathBuf},
};

/// The App Store Connect API key that is signed in. The private key itself lives in the Keychain.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct AppleAccount {
  pub issuer_id: String,
  pub key_id: String,
}

/// The Google Play service account that is connected. The private key itself lives in the Keychain.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct GoogleAccount {
  pub client_email: String,
}

/// What one store shows about an app: the fields both App Store Connect and Google Play require.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct StoreListing {
  pub name: String,
  pub short_description: String,
  pub description: String,
  /// The header image file the user chose (the feature graphic on Google Play).
  pub header_image: Option<PathBuf>,
}

/// A group of one product's apps: the name the user gave it, its listing in each store and the project folder of each app.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct Category {
  pub id: String,
  pub name: String,
  pub ios: StoreListing,
  pub android: StoreListing,
  /// The project folder of each app; a platform with a folder is active.
  pub ios_folder: Option<PathBuf>,
  pub android_folder: Option<PathBuf>,
  /// The setup screen after creating the category was completed.
  pub setup_done: bool,
}

/// The language of the AppForge interface.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
  #[default]
  English,
  Turkish,
}

impl Language {
  pub const ALL: [Language; 2] = [Language::English, Language::Turkish];

  /// The name of the language in that language, so people find their own.
  pub fn native_name(self) -> &'static str {
    match self {
      Language::English => "English",
      Language::Turkish => "Türkçe",
    }
  }
}

/// How the window was left.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowMode {
  #[default]
  Windowed,
  Maximized,
  Fullscreen,
}

/// Where the window was and how big, in points. In a maximized or full-screen window these are the bounds to come back to.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct WindowState {
  pub mode: WindowMode,
  pub x: i32,
  pub y: i32,
  pub width: i32,
  pub height: i32,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct Settings {
  pub skip_update_check_on_launch: bool,
  pub language: Language,
  pub apple: Option<AppleAccount>,
  pub google: Option<GoogleAccount>,
  /// The categories in the left column, in the order the user made them.
  pub categories: Vec<Category>,
  /// The window as it was left, so the next launch opens the same way.
  pub window: Option<WindowState>,
}

impl Settings {
  /// A missing file is the default settings; an unreadable one is an error so it is never overwritten silently.
  pub fn load(path: &Path) -> io::Result<Self> {
    match fs::read(path) {
      Ok(data) => serde_json::from_slice(&data).map_err(io::Error::other),
      Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
      Err(error) => Err(error),
    }
  }

  pub fn save(&self, path: &Path) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| io::Error::other("Missing data directory"))?;
    fs::create_dir_all(parent)?;
    let data = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, data)?;
    fs::rename(temporary, path)
  }
}
