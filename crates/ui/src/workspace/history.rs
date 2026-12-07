//! The version history of the open product's listing: recording a new value of a field, loading the history, restoring a version.

use super::*;
use appforge_storage::{push_new, HistoryEntry, HistorySource};
use std::time::{SystemTime, UNIX_EPOCH};

/// The key a platform has in the history file.
fn platform_key(platform: Platform) -> &'static str {
  match platform {
    Platform::Ios => "ios",
    Platform::Android => "android",
  }
}

impl Workspace {
  /// Reads the history of the open product on a background task.
  pub(super) fn load_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.history.clear();
    let Some(id) = self.selected_category.clone() else { return };
    let store = self.history_store.clone();
    let requested = id.clone();
    self.tasks.history_load = Some(cx.spawn_in(window, async move |this, cx| {
      let history = cx.background_spawn(async move { store.load(&id) }).await;
      this
        .update(cx, |this, cx| {
          if this.selected_category.as_deref() == Some(requested.as_str()) {
            this.history = history;
            cx.notify();
          }
        })
        .ok();
    }));
  }

  /// Records the values the fields of `platform` got. A value equal to the field's latest version is not a new version.
  /// `fields` pairs the field (`name`, `short`, `description`) with its value.
  pub(crate) fn record_history(
    &mut self,
    platform: Platform,
    fields: Vec<(&'static str, String)>,
    source: HistorySource,
    window: &mut Window,
    cx: &mut Context<Self>,
  ) {
    let Some(id) = self.selected_category.clone() else { return };
    let time = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs());
    let entries = fields.into_iter().map(|(field, value)| HistoryEntry {
      time,
      platform: platform_key(platform).to_owned(),
      field: field.to_owned(),
      value,
      source,
    });
    if !push_new(&mut self.history, entries) {
      return;
    }
    let (store, history, l) = (self.history_store.clone(), self.history.clone(), self.settings.language);
    self.tasks.history_save = Some(cx.spawn_in(window, async move |this, cx| {
      if let Err(error) = cx.background_spawn(async move { store.save(&id, &history) }).await {
        this.update_in(cx, |_, window, cx| Self::error(window, cx, trf(l, "historyNotSaved", &[&error.to_string()]))).ok();
      }
    }));
    cx.notify();
  }

  /// Puts an older value back into its field. It stays unsaved until the user saves.
  pub fn restore_version(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
    let Some(entry) = self.history.get(index).cloned() else { return };
    let platform = if entry.platform == "ios" { Platform::Ios } else { Platform::Android };
    let form = self.listings.of(platform);
    match entry.field.as_str() {
      "name" => set_input(&form.name, &entry.value, window, cx),
      "short" => set_input(&form.short_description, &entry.value, window, cx),
      _ => set_area(&form.description, &entry.value, window, cx),
    }
    Self::success(window, cx, tr(self.settings.language, "chatEditApplied"));
    cx.notify();
  }

  /// Whether the saved text of `platform` differs from what its store is known to have.
  pub(crate) fn differs_from_store(&self, platform: Platform) -> bool {
    let Some(listing) = self.listing_of(platform) else { return false };
    let published = listing.published.clone().unwrap_or_default();
    listing.name != published.name || listing.short_description != published.short_description || listing.description != published.description
  }
}
