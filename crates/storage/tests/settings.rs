use appforge_storage::{
  AppleAccount, Category, GoogleAccount, Language, MemorySecrets, SecretKey, SecretStore, Settings, StoreListing, WindowMode, WindowState,
};
use std::{
  fs,
  sync::atomic::{AtomicUsize, Ordering},
};

fn temporary_dir(name: &str) -> std::path::PathBuf {
  // The counter keeps parallel tests apart: the clock alone can return the same value twice.
  static NEXT: AtomicUsize = AtomicUsize::new(0);
  let dir = std::env::temp_dir().join(format!("appforge-{name}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
  fs::create_dir_all(&dir).unwrap();
  dir
}

#[test]
fn settings_round_trip_and_a_missing_file_is_the_default() {
  let dir = temporary_dir("settings");
  let path = dir.join("nested").join("settings.json");
  assert_eq!(Settings::load(&path).unwrap(), Settings::default());
  let settings = Settings {
    apple: Some(AppleAccount { issuer_id: "issuer".into(), key_id: "KEY123".into() }),
    google: Some(GoogleAccount { client_email: "bot@example.iam.gserviceaccount.com".into() }),
    ..Default::default()
  };
  settings.save(&path).unwrap();
  assert_eq!(Settings::load(&path).unwrap(), settings);
  fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_unreadable_settings_file_is_an_error_not_the_default() {
  let dir = temporary_dir("settings-bad");
  let path = dir.join("settings.json");
  fs::write(&path, "not json").unwrap();
  assert!(Settings::load(&path).is_err());
  fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_fields_fall_back_to_defaults_and_old_fields_are_ignored() {
  let dir = temporary_dir("settings-partial");
  let path = dir.join("settings.json");
  fs::write(&path, r#"{"apple":{"issuer_id":"a","key_id":"b"},"onboarded":true,"ai":{"provider":"openai"}}"#).unwrap();
  let settings = Settings::load(&path).unwrap();
  assert!(settings.categories.is_empty() && settings.google.is_none());
  assert_eq!(settings.language, Language::English);
  fs::remove_dir_all(dir).unwrap();
}

#[test]
fn categories_keep_one_listing_per_store() {
  let dir = temporary_dir("categories");
  let path = dir.join("settings.json");
  let ios = StoreListing {
    name: "Hexumi".into(),
    short_description: "Hex word puzzle".into(),
    description: "A calm puzzle.".into(),
    header_image: None,
    app_id: "com.example.hexumi".into(),
    published: None,
  };
  let android = StoreListing { header_image: Some("/images/header.png".into()), ..ios.clone() };
  let settings = Settings {
    language: Language::Turkish,
    categories: vec![Category {
      id: "c1".into(),
      name: "Hexumi".into(),
      ios,
      android,
      ios_folder: Some("/code/hexumi-ios".into()),
      android_folder: None,
      folder_shared: false,
      removed: false,
      setup_done: true,
    }],
    ..Default::default()
  };
  settings.save(&path).unwrap();
  assert!(fs::read_to_string(&path).unwrap().contains("\"turkish\""));
  assert_eq!(Settings::load(&path).unwrap(), settings);
  fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_window_state_is_kept_and_old_settings_without_it_still_load() {
  let dir = temporary_dir("window");
  let path = dir.join("settings.json");
  fs::write(&path, "{}").unwrap();
  assert_eq!(Settings::load(&path).unwrap().window, None);
  let settings = Settings { window: Some(WindowState { mode: WindowMode::Maximized, x: 40, y: 60, width: 1200, height: 800 }), ..Default::default() };
  settings.save(&path).unwrap();
  assert_eq!(Settings::load(&path).unwrap().window, settings.window);
  fs::remove_dir_all(dir).unwrap();
}

#[test]
fn memory_secrets_store_read_and_delete() {
  let secrets = MemorySecrets::default();
  assert_eq!(secrets.get(SecretKey::ApplePrivateKey).unwrap(), None);
  secrets.set(SecretKey::GoogleServiceAccount, "{}").unwrap();
  assert_eq!(secrets.get(SecretKey::GoogleServiceAccount).unwrap().as_deref(), Some("{}"));
  assert_eq!(secrets.get(SecretKey::ApplePrivateKey).unwrap(), None);
  secrets.delete(SecretKey::GoogleServiceAccount).unwrap();
  assert_eq!(secrets.get(SecretKey::GoogleServiceAccount).unwrap(), None);
}

#[test]
fn the_theme_defaults_to_the_system_and_is_kept() {
  use appforge_storage::ThemePreference;
  assert_eq!(Settings::default().theme, ThemePreference::System);
  let dir = tempfile::tempdir().unwrap();
  let path = dir.path().join("settings.json");
  std::fs::write(&path, r#"{"theme":"dark"}"#).unwrap();
  assert_eq!(Settings::load(&path).unwrap().theme, ThemePreference::Dark);
  std::fs::write(&path, "{}").unwrap();
  assert_eq!(Settings::load(&path).unwrap().theme, ThemePreference::System);
}

#[test]
fn the_tab_of_each_listing_field_is_kept() {
  use appforge_storage::ListingTab;
  assert_eq!(Settings::default().listing_tabs, [ListingTab::All; 4]);
  let dir = tempfile::tempdir().unwrap();
  let path = dir.path().join("settings.json");
  std::fs::write(&path, r#"{"listing_tabs":["all","ios","android","all"]}"#).unwrap();
  assert_eq!(Settings::load(&path).unwrap().listing_tabs, [ListingTab::All, ListingTab::Ios, ListingTab::Android, ListingTab::All]);
}
