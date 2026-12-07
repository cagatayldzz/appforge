//! The AI chat history: starting a new conversation, saving each one as it grows, and opening or deleting an older one.

use super::*;
use appforge_storage::{ChatRecord, ChatStore};

impl Workspace {
  /// Starts a new conversation. The old one stays in the history.
  pub fn new_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.chat.messages.clear();
    self.chat.record = ChatRecord::new();
    self.chat.busy = false;
    self.chat.history_open = false;
    self.tasks.chat = None;
    let input = self.chat.input.clone();
    window.defer(cx, move |window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
    cx.notify();
  }

  /// Shows the saved conversations, the latest first.
  pub fn show_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.chat.history_open = !self.chat.history_open;
    if self.chat.history_open {
      let store = self.chat.store.clone();
      self.tasks.chat_history = Some(cx.spawn_in(window, async move |this, cx| {
        let records = cx.background_spawn(async move { store.list() }).await;
        this
          .update(cx, |this, cx| {
            this.chat.history = records;
            cx.notify();
          })
          .ok();
      }));
    }
    cx.notify();
  }

  /// Opens a saved conversation to read and continue it.
  pub fn open_chat(&mut self, id: &str, cx: &mut Context<Self>) {
    let Some(record) = self.chat.history.iter().find(|record| record.id == id).cloned() else { return };
    self.chat.messages = record.messages.iter().map(|entry| ChatMessage::new(entry.from_user, &entry.text)).collect();
    self.chat.record = record;
    self.chat.busy = false;
    self.chat.history_open = false;
    self.tasks.chat = None;
    self.chat.scroll.scroll_to_bottom();
    cx.notify();
  }

  /// Removes a saved conversation; deleting the open one starts a new one.
  pub fn delete_chat(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
    self.chat.history.retain(|record| record.id != id);
    let store = self.chat.store.clone();
    let owned = id.to_owned();
    self.run_chat_io(window, cx, move || store.delete(&owned));
    if self.chat.record.id == id {
      self.new_chat(window, cx);
      self.chat.history_open = true;
    }
    cx.notify();
  }

  /// Puts a value the assistant proposed into the listing fields. It stays unsaved until the user presses Save.
  pub fn apply_chat_edit(&mut self, message: usize, edit: usize, window: &mut Window, cx: &mut Context<Self>) {
    use crate::chat_edits::EditField;
    let l = self.settings.language;
    if self.category().is_none() || self.show_settings || self.editing_category || self.needs_setup() {
      Self::error(window, cx, tr(l, "chatApplyNeedsForm"));
      return;
    }
    let Some(proposal) = self.chat.messages.get(message).and_then(|message| message.edits.get(edit)).cloned() else { return };
    for (platform, wanted) in [(Platform::Ios, proposal.ios), (Platform::Android, proposal.android)] {
      if !wanted {
        continue;
      }
      let form = self.listings.of(platform);
      match proposal.field {
        EditField::Name => set_input(&form.name, &proposal.value, window, cx),
        EditField::Short => set_input(&form.short_description, &proposal.value, window, cx),
        EditField::Description => set_area(&form.description, &proposal.value, window, cx),
      }
    }
    if let Some(edit) = self.chat.messages.get_mut(message).and_then(|message| message.edits.get_mut(edit)) {
      edit.applied = true;
    }
    Self::success(window, cx, tr(l, "chatEditApplied"));
    cx.notify();
  }

  /// Writes the open conversation to its file.
  pub(super) fn save_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let store = self.chat.store.clone();
    let record = self.chat.record.clone();
    self.run_chat_io(window, cx, move || store.save(&record));
  }

  /// Runs a file operation of the history on a background task; a failure shows as a notification.
  fn run_chat_io(&mut self, window: &mut Window, cx: &mut Context<Self>, work: impl FnOnce() -> std::io::Result<()> + Send + 'static) {
    let l = self.settings.language;
    cx.spawn_in(window, async move |this, cx| {
      if let Err(error) = cx.background_spawn(async move { work() }).await {
        this.update_in(cx, |_, window, cx| Self::error(window, cx, trf(l, "chatNotSaved", &[&error.to_string()]))).ok();
      }
    })
    .detach();
  }

  /// The store of the history, for the state of the window.
  pub(super) fn chat_store(data_dir: &std::path::Path) -> ChatStore {
    ChatStore::new(data_dir)
  }
}
