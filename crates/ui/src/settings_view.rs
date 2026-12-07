//! The pages of Settings: general, connections, about.

use crate::{
  i18n::tr,
  widgets::{centered_with_width, setting_row},
  workspace::{SettingsPage, Workspace},
};
use gpui_kit::{
  component::{scroll::ScrollableElement as _, select::Select, v_flex},
  *,
};

/// How wide the fields in Settings get.
const FIELD_WIDTH: f32 = 360.;

impl Workspace {
  fn settings_page_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    match self.settings_page {
      SettingsPage::General => v_flex()
        .child(setting_row(
          tr(l, "language"),
          Some(tr(l, "chooseTheLanguageOf")),
          div().w(px(FIELD_WIDTH)).max_w_full().child(Select::new(&self.language_select)),
          cx,
        ))
        .into_any_element(),
      SettingsPage::Connections => self.connections_body(cx),
      SettingsPage::Ai => self.ai_body(cx),
      SettingsPage::Sync => self.sync_body(cx),
      SettingsPage::About => self.about_body(cx),
    }
  }

  pub(crate) fn render_settings(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let heading = div().text_xl().font_weight(FontWeight::SEMIBOLD).child(tr(l, self.settings_page.label()));
    let body = self.settings_page_body(cx);
    let width = rems(62.);
    v_flex()
      .id("settings")
      .flex_1()
      .min_h_0()
      .overflow_y_scrollbar()
      .child(centered_with_width(v_flex().py_6().gap_4().child(heading).child(body), width))
  }
}
