//! The version history of the listing as a simple timeline: the latest values of every field, grouped by day, each with a Restore button.

use crate::{
  i18n::tr,
  listing_view::platform_logo,
  theme::{colors, FONT_SIZE_SM},
  workspace::{Platform, Workspace},
};
use appforge_storage::HistorySource;
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex, v_flex, Sizable as _,
  },
  *,
};

/// The most versions the timeline shows.
const SHOWN: usize = 60;
/// Longest value shown on a timeline row; the rest is cut.
const SHOWN_CHARACTERS: usize = 90;

impl Workspace {
  /// The timeline, latest first: a dot and the day, then a bordered list of that day's versions.
  pub(crate) fn render_history(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let title = div().text_size(FONT_SIZE_SM).font_weight(FontWeight::MEDIUM).text_color(c.text_secondary).child(tr(l, "history"));
    if self.history.is_empty() {
      return v_flex()
        .w_full()
        .gap_2()
        .child(title)
        .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "noHistory")))
        .into_any_element();
    }
    // Days, newest first; each holds the indexes of its versions, newest first.
    let mut days: Vec<(String, Vec<usize>)> = Vec::new();
    for index in (0..self.history.len()).rev().take(SHOWN) {
      let day = crate::workspace::chat_time(self.history[index].time).chars().take(10).collect::<String>();
      match days.last_mut() {
        Some((last, indexes)) if *last == day => indexes.push(index),
        _ => days.push((day, vec![index])),
      }
    }
    let groups: Vec<AnyElement> = days
      .into_iter()
      .map(|(day, indexes)| {
        let rows: Vec<AnyElement> = indexes.into_iter().map(|index| self.history_row(index, cx)).collect();
        v_flex()
          .w_full()
          .gap_2()
          .child(
            h_flex()
              .gap_2()
              .items_center()
              .text_size(FONT_SIZE_SM)
              .text_color(c.text_secondary)
              .child(div().size_2().rounded_full().bg(c.control_border))
              .child(day),
          )
          .child(
            v_flex()
              .w_full()
              .ml_1()
              .pl_3()
              .border_l_1()
              .border_color(c.border)
              .child(v_flex().w_full().rounded_lg().border_1().border_color(c.border).children(rows)),
          )
          .into_any_element()
      })
      .collect();
    v_flex().w_full().gap_3().child(title).children(groups).into_any_element()
  }

  /// One version: which store and field, the value, where it came from and when, and Restore.
  fn history_row(&mut self, index: usize, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let entry = &self.history[index];
    let platform = if entry.platform == "ios" { Platform::Ios } else { Platform::Android };
    let field = tr(
      l,
      match entry.field.as_str() {
        "name" => "appName",
        "short" => "shortDescription",
        _ => "fullDescription",
      },
    );
    let source = tr(
      l,
      match entry.source {
        HistorySource::Saved => "historySaved",
        HistorySource::Loaded => "historyLoaded",
        HistorySource::Sent => "historySent",
      },
    );
    let value = if entry.value.is_empty() {
      tr(l, "emptyValue").to_string()
    } else if entry.value.chars().count() > SHOWN_CHARACTERS {
      format!("{}…", entry.value.chars().take(SHOWN_CHARACTERS).collect::<String>())
    } else {
      entry.value.clone()
    };
    let time: String = crate::workspace::chat_time(entry.time).chars().skip(11).take(5).collect();
    h_flex()
      .w_full()
      .gap_2()
      .px_3()
      .py_2()
      .items_center()
      .border_b_1()
      .border_color(c.border)
      .child(
        v_flex()
          .flex_1()
          .min_w_0()
          .gap_0p5()
          .child(
            h_flex()
              .gap_1p5()
              .items_center()
              .text_size(FONT_SIZE_SM)
              .font_weight(FontWeight::MEDIUM)
              .child(platform_logo(platform).size_3p5())
              .child(field),
          )
          .child(div().text_size(FONT_SIZE_SM).child(value))
          .child(div().text_xs().text_color(c.text_secondary).child(format!("{source} · {time} UTC"))),
      )
      .child(
        Button::new(SharedString::from(format!("restore-version-{index}")))
          .label(tr(l, "restore"))
          .ghost()
          .small()
          .on_click(cx.listener(move |this, _, window, cx| this.restore_version(index, window, cx))),
      )
      .into_any_element()
  }
}
