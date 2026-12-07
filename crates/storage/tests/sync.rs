use appforge_storage::{merge, PortableCategory, PortableData, SyncRepo};
use std::{path::Path, process::Command, sync::Once};

fn git(dir: &Path, args: &[&str]) {
  let status = Command::new("git").current_dir(dir).args(args).status().unwrap();
  assert!(status.success(), "git {args:?} failed");
}

/// The commits need an identity; the tests bring their own so they do not depend on the machine's Git setup.
fn identity() {
  static ONCE: Once = Once::new();
  ONCE.call_once(|| {
    for (name, value) in [
      ("GIT_AUTHOR_NAME", "Test"),
      ("GIT_AUTHOR_EMAIL", "test@example.com"),
      ("GIT_COMMITTER_NAME", "Test"),
      ("GIT_COMMITTER_EMAIL", "test@example.com"),
    ] {
      std::env::set_var(name, value);
    }
  });
}

fn category(id: &str, name: &str) -> PortableCategory {
  PortableCategory { id: id.into(), name: name.into(), setup_done: true, ..Default::default() }
}

fn data(categories: Vec<PortableCategory>) -> PortableData {
  PortableData { categories, ..Default::default() }
}

fn remote() -> (tempfile::TempDir, String) {
  identity();
  let dir = tempfile::tempdir().unwrap();
  git(dir.path(), &["init", "--bare", "-b", "main", "remote.git"]);
  let url = dir.path().join("remote.git").display().to_string();
  (dir, url)
}

#[test]
fn the_first_sync_pushes_and_another_machine_receives_the_categories() {
  let (_remote, url) = remote();
  let first = tempfile::tempdir().unwrap();
  let report = SyncRepo::new(first.path().join("sync"), &url).sync(&data(vec![category("c1", "Hexumi")])).unwrap();
  assert!(report.committed);
  assert_eq!(report.conflicts, 0);

  let second = tempfile::tempdir().unwrap();
  let received = SyncRepo::new(second.path().join("sync"), &url).sync(&data(vec![])).unwrap();
  assert_eq!(received.merged.categories, vec![category("c1", "Hexumi")]);
  assert!(!received.committed, "nothing new to commit on the second machine");
}

#[test]
fn a_change_on_one_machine_reaches_the_other_and_history_is_kept() {
  let (_remote, url) = remote();
  let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
  let machine_a = SyncRepo::new(a.path().join("sync"), &url);
  let machine_b = SyncRepo::new(b.path().join("sync"), &url);
  machine_a.sync(&data(vec![category("c1", "Hexumi")])).unwrap();
  machine_b.sync(&data(vec![])).unwrap();
  machine_a.sync(&data(vec![category("c1", "Hexumi Game")])).unwrap();
  let report = machine_b.sync(&data(vec![category("c1", "Hexumi")])).unwrap();
  assert_eq!(report.merged.categories[0].name, "Hexumi Game");
  let log = Command::new("git").current_dir(a.path().join("sync")).args(["log", "--oneline"]).output().unwrap();
  assert_eq!(String::from_utf8_lossy(&log.stdout).lines().count(), 2, "one commit per change");
}

#[test]
fn a_sync_without_changes_makes_no_commit() {
  let (_remote, url) = remote();
  let dir = tempfile::tempdir().unwrap();
  let repo = SyncRepo::new(dir.path().join("sync"), &url);
  let local = data(vec![category("c1", "Hexumi")]);
  assert!(repo.sync(&local).unwrap().committed);
  assert!(!repo.sync(&local).unwrap().committed);
}

#[test]
fn a_category_changed_on_both_sides_keeps_the_local_version_and_is_counted() {
  let base = data(vec![category("c1", "Hexumi")]);
  let (merged, conflicts) = merge(&base, &data(vec![category("c1", "Remote")]), &data(vec![category("c1", "Local")]));
  assert_eq!(conflicts, 1);
  assert_eq!(merged.categories[0].name, "Local");
}

#[test]
fn a_side_that_did_not_change_takes_the_other_sides_version() {
  let base = data(vec![category("c1", "Hexumi"), category("c2", "Kintsu")]);
  let remote = data(vec![category("c1", "Hexumi 2"), category("c2", "Kintsu"), category("c3", "New")]);
  let local = data(vec![category("c1", "Hexumi"), category("c2", "Kintsu Local")]);
  let (merged, conflicts) = merge(&base, &remote, &local);
  assert_eq!(conflicts, 0);
  let names: Vec<&str> = merged.categories.iter().map(|category| category.name.as_str()).collect();
  assert_eq!(names, ["Hexumi 2", "Kintsu Local", "New"]);
}
