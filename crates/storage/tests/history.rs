use appforge_storage::{push_new, HistoryEntry, HistorySource, HistoryStore};

fn entry(platform: &str, field: &str, value: &str, time: u64) -> HistoryEntry {
  HistoryEntry { time, platform: platform.into(), field: field.into(), value: value.into(), source: HistorySource::Saved }
}

#[test]
fn a_value_equal_to_the_latest_of_its_field_is_not_a_new_version() {
  let mut history = Vec::new();
  assert!(push_new(&mut history, [entry("ios", "name", "Hexumi", 1), entry("android", "name", "Hexumi", 1)]));
  assert!(!push_new(&mut history, [entry("ios", "name", "Hexumi", 2)]));
  assert!(push_new(&mut history, [entry("ios", "name", "Hexumi Word Puzzle", 3)]));
  // Going back to an older value is a new version too.
  assert!(push_new(&mut history, [entry("ios", "name", "Hexumi", 4)]));
  assert_eq!(history.len(), 4);
}

#[test]
fn the_history_is_kept_between_runs_and_is_per_product() {
  let dir = tempfile::tempdir().unwrap();
  let store = HistoryStore::new(dir.path());
  store.save("category-1", &[entry("ios", "short", "Trace words", 5)]).unwrap();
  assert_eq!(store.load("category-1")[0].value, "Trace words");
  assert!(store.load("category-2").is_empty());
}

#[test]
fn an_unreadable_file_is_an_empty_history_and_stays_on_disk() {
  let dir = tempfile::tempdir().unwrap();
  let store = HistoryStore::new(dir.path());
  std::fs::create_dir_all(dir.path().join("history")).unwrap();
  std::fs::write(dir.path().join("history").join("broken.json"), "{ not json").unwrap();
  assert!(store.load("broken").is_empty());
  assert!(dir.path().join("history").join("broken.json").exists());
}

#[test]
fn an_id_that_is_not_a_plain_token_is_refused() {
  let dir = tempfile::tempdir().unwrap();
  let store = HistoryStore::new(dir.path());
  assert!(store.load("../settings").is_empty());
  assert!(store.save("../evil", &[]).is_err());
}

#[test]
fn the_oldest_entries_go_when_there_are_too_many() {
  let mut history = Vec::new();
  for index in 0..520 {
    push_new(&mut history, [entry("ios", "name", &format!("v{index}"), index)]);
  }
  assert_eq!(history.len(), 500);
  assert_eq!(history[0].value, "v20");
}
