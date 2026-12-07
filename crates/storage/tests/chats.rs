use appforge_storage::{ChatRecord, ChatStore};

#[test]
fn a_saved_chat_is_listed_loaded_and_deleted() {
  let dir = tempfile::tempdir().unwrap();
  let store = ChatStore::new(dir.path());
  let mut chat = ChatRecord::new();
  chat.push(true, "  Make the   subtitle shorter, please ");
  chat.push(false, "Try: Trace words");
  store.save(&chat).unwrap();
  let listed = store.list();
  assert_eq!(listed.len(), 1);
  assert_eq!(listed[0].title, "Make the subtitle shorter, please");
  assert_eq!(store.load(&chat.id).unwrap().messages.len(), 2);
  store.delete(&chat.id).unwrap();
  assert!(store.list().is_empty());
}

#[test]
fn the_most_recent_chat_comes_first_and_broken_files_are_skipped() {
  let dir = tempfile::tempdir().unwrap();
  let store = ChatStore::new(dir.path());
  let mut old = ChatRecord::new();
  old.push(true, "old");
  old.updated = 10;
  let mut new = ChatRecord::new();
  new.push(true, "new");
  new.updated = 20;
  store.save(&old).unwrap();
  store.save(&new).unwrap();
  std::fs::write(dir.path().join("chats").join("broken.json"), "{ not json").unwrap();
  let titles: Vec<_> = store.list().into_iter().map(|chat| chat.title).collect();
  assert_eq!(titles, ["new", "old"]);
  assert!(dir.path().join("chats").join("broken.json").exists());
}

#[test]
fn an_id_that_is_not_a_plain_token_is_refused() {
  let dir = tempfile::tempdir().unwrap();
  let store = ChatStore::new(dir.path());
  assert!(store.load("../settings").is_err());
  let chat = ChatRecord { id: "../evil".into(), ..ChatRecord::default() };
  assert!(store.save(&chat).is_err());
}
