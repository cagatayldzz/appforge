//! Saving the listing: which fields differ from what is saved, and the dialog that shows them before they are written.

use super::*;
use crate::{
  listing_view::platform_logo,
  theme::{colors, FONT_SIZE_SM},
};
use gpui_kit::component::{
  button::{Button, ButtonVariants as _},
  h_flex,
  scroll::ScrollableElement as _,
  v_flex,
};

/// How wide the dialog with the changes is.
const DIALOG_WIDTH: f32 = 560.;
/// Longest text shown for one side of a change; the rest is cut.
const SHOWN_CHARACTERS: usize = 400;

/// One field whose value in the form differs from the saved one.
#[derive(Clone)]
struct Change {
  platform: Platform,
  label: &'static str,
  old: String,
  new: String,
}

impl Workspace {
  /// The fields of the form that differ from the saved listing, in the order of the form.
  fn pending_changes(&self, cx: &App) -> Vec<Change> {
    let mut changes = Vec::new();
    let Some(category) = self.category() else { return changes };
    for platform in [Platform::Ios, Platform::Android] {
      let (saved, id_label) = match platform {
        Platform::Ios => (&category.ios, "bundleId"),
        Platform::Android => (&category.android, "packageName"),
      };
      let form = self.listings.of(platform);
      for (label, old, new) in [
        ("appName", &saved.name, read_input(&form.name, cx)),
        ("shortDescription", &saved.short_description, read_input(&form.short_description, cx)),
        ("fullDescription", &saved.description, read_area(&form.description, cx)),
        (id_label, &saved.app_id, read_input(&form.app_id, cx)),
      ] {
        if *old != new {
          changes.push(Change { platform, label, old: old.clone(), new });
        }
      }
    }
    changes
  }

  /// Puts the changed text fields into the version history before they are saved.
  pub(super) fn record_pending_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    for platform in [Platform::Ios, Platform::Android] {
      let fields: Vec<(&'static str, String)> = self
        .pending_changes(cx)
        .into_iter()
        .filter(|change| change.platform == platform)
        .filter_map(|change| {
          let field = match change.label {
            "appName" => "name",
            "shortDescription" => "short",
            "fullDescription" => "description",
            _ => return None,
          };
          Some((field, change.new))
        })
        .collect();
      self.record_history(platform, fields, appforge_storage::HistorySource::Saved, window, cx);
    }
  }

  /// Whether Save has anything to write.
  pub(crate) fn has_unsaved_changes(&self, cx: &App) -> bool {
    !self.pending_changes(cx).is_empty()
  }

  /// Save: shows what changed and writes it only when the user confirms.
  pub(crate) fn confirm_save_listing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let changes = self.pending_changes(cx);
    if changes.is_empty() {
      return;
    }
    let workspace = cx.entity();
    window.open_dialog(cx, move |dialog, _, cx| {
      let c = colors(cx);
      let workspace = workspace.clone();
      let cut = |text: &str| -> String {
        if text.is_empty() {
          tr(l, "emptyValue").to_string()
        } else if text.chars().count() > SHOWN_CHARACTERS {
          format!("{}…", text.chars().take(SHOWN_CHARACTERS).collect::<String>())
        } else {
          text.to_owned()
        }
      };
      let block = |mark: &'static str, text: String, tint: Hsla| {
        h_flex()
          .w_full()
          .gap_2()
          .items_start()
          .p_2()
          .rounded_md()
          .bg(tint.opacity(0.12))
          .text_size(FONT_SIZE_SM)
          .child(div().text_color(tint).child(mark))
          .child(div().flex_1().min_w_0().child(text))
      };
      let rows = changes.iter().map(|change| {
        v_flex()
          .w_full()
          .gap_1()
          .child(
            h_flex()
              .gap_1p5()
              .items_center()
              .text_size(FONT_SIZE_SM)
              .font_weight(FontWeight::MEDIUM)
              .text_color(c.text)
              .child(platform_logo(change.platform).size_4())
              .child(format!("{} · {}", change.platform.label(), tr(l, change.label))),
          )
          .child(block("−", cut(&change.old), c.danger))
          .child(block("+", cut(&change.new), c.success))
      });
      let footer = h_flex()
        .justify_end()
        .gap_2()
        .w_full()
        .child(Button::new("save-changes-cancel").label(tr(l, "cancel")).outline().on_click(|_, window, cx| window.close_dialog(cx)))
        .child(Button::new("save-changes-confirm").label(tr(l, "save")).primary().on_click(move |_, window, cx| {
          window.close_dialog(cx);
          workspace.update(cx, |this, cx| this.save_listing(window, cx));
        }));
      dialog
        .w(px(DIALOG_WIDTH))
        .title(tr(l, "saveChangesTitle"))
        .child(
          v_flex()
            .gap_3()
            .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "saveChangesText")))
            .child(v_flex().id("save-changes").max_h(rems(24.)).gap_3().overflow_y_scrollbar().children(rows)),
        )
        .footer(footer)
    });
  }
}
