//! `Render for Workspace`: the title band and which screen shows.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE},
  window_state::TITLE_BAR_HEIGHT,
  workspace::{Load, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    spinner::Spinner,
    v_flex, ActiveTheme, Icon, IconName, Sizable as _, TitleBar,
  },
  *,
};

impl Render for Workspace {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let theme = cx.theme().clone();
    let l = self.settings.language;
    let body = if self.starting {
      v_flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_2()
        .child(Spinner::new())
        .child(div().text_sm().text_color(theme.muted_foreground).child(tr(l, "openingYourKeychain")))
        .into_any_element()
    } else {
      // The home page takes the whole width; a category and Settings have the sidebar next to them.
      let sidebar = (self.show_settings || self.selected_category.is_some()).then(|| self.render_sidebar(window, cx));
      let main = v_flex().flex_1().h_full().min_w_0().min_h_0().overflow_hidden().child(self.render_main(window, cx));
      h_flex().flex_1().min_h_0().child(self.render_rail(cx)).children(sidebar).child(main).into_any_element()
    };
    let c = colors(cx);
    // After a jump from another page, a way back to it sits in the title bar, next to the window buttons.
    let back = self.back_tab.filter(|_| self.client.is_some() && !self.show_settings && self.selected_category.is_some()).map(|origin| {
      Button::new("back-to-page")
        .icon(Icon::new(IconName::ArrowLeft))
        .label(tr(l, origin.label()))
        .ghost()
        .small()
        .tooltip(trf(l, "backTo", &[&tr(l, origin.label())]))
        .on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx)))
    });
    v_flex()
      .size_full()
      .bg(theme.background)
      .text_color(theme.foreground)
      .text_size(FONT_SIZE)
      // The title bar is the drag area for moving the window.
      .child(TitleBar::new().h(TITLE_BAR_HEIGHT).pl(px(96.)).bg(c.rail).border_b_1().border_color(c.border).children(back))
      .child(body)
  }
}

impl Workspace {
  fn render_main(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let content = if self.show_settings {
      self.render_settings(crate::widgets::has_room_for_columns(window), cx).into_any_element()
    } else if self.selected_category.is_some() {
      self.render_category_main(window, cx)
    } else if self.client.is_none() {
      self.render_home_prompt(cx)
    } else {
      match &self.apps {
        Load::Ready(apps) if apps.is_empty() => self.render_message(tr(l, "noAppsFound"), tr(l, "thisAppStoreConnect"), cx).into_any_element(),
        Load::Failed(message) => self.render_message(tr(l, "couldNotLoadYour"), message.clone(), cx).into_any_element(),
        _ => self.render_apps(window, cx).into_any_element(),
      }
    };
    v_flex().id("main").flex_1().min_w_0().min_h_0().overflow_hidden().child(content)
  }
}
