//! Saving settings and the remembered window place.

use super::*;

impl Workspace {
  pub fn set_language(&mut self, language: Language, window: &mut Window, cx: &mut Context<Self>) {
    if self.settings.language == language {
      return;
    }
    self.settings.language = language;
    self.save_settings(window, cx);
    cx.notify();
  }

  /// Light, dark, or the system's look.
  pub fn set_theme(&mut self, theme: appforge_storage::ThemePreference, window: &mut Window, cx: &mut Context<Self>) {
    if self.settings.theme == theme {
      return;
    }
    self.settings.theme = theme;
    crate::theme::apply_theme(theme, window, cx);
    self.save_settings(window, cx);
    cx.notify();
  }

  pub fn save_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.settings_locked {
      Self::error(window, cx, tr(self.settings.language, "theSettingsFileCould"));
      return;
    }
    if let Err(error) = self.settings.save(&self.data_dir.join("settings.json")) {
      Self::error(window, cx, trf(self.settings.language, "couldNotSaveSettings", &[&error.to_string()]));
    }
  }

  /// Remembers the size and place of the window, so the next launch opens the same way. Dragging an edge changes the
  /// bounds many times a second, so the file is written once the window has been still for a moment.
  pub(super) fn remember_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let state = crate::window_state::state_of(window);
    if self.settings.window == Some(state) {
      return;
    }
    self.settings.window = Some(state);
    self.tasks.window = Some(cx.spawn_in(window, async move |this, cx| {
      cx.background_executor().timer(WINDOW_SAVE_DELAY).await;
      this
        .update(cx, |this, _| {
          // A settings file that could not be read is never overwritten; losing the window place is not worth a warning.
          if !this.settings_locked {
            if let Err(error) = this.settings.save(&this.data_dir.join("settings.json")) {
              eprintln!("Could not save the window place: {error}");
            }
          }
        })
        .ok();
    }));
  }

  /// Writes the remembered window place now; used when the app quits before the delayed write.
  pub(super) fn save_window_now(&mut self) {
    if self.settings_locked || self.settings.window.is_none() {
      return;
    }
    if let Err(error) = self.settings.save(&self.data_dir.join("settings.json")) {
      eprintln!("Could not save the window place: {error}");
    }
  }
}
