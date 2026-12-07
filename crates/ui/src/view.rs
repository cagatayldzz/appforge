//! `Render for Workspace`: the title band and which screen shows.

use crate::{
  theme::{colors, FONT_SIZE},
  window_state::TITLE_BAR_HEIGHT,
  workspace::Workspace,
};
use gpui_kit::{
  component::{h_flex, v_flex, ActiveTheme, TitleBar},
  *,
};

impl Render for Workspace {
  fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let theme = cx.theme().clone();
    let c = colors(cx);
    // Settings and a category have the sidebar next to them; the home page takes the whole width.
    let sidebar = (self.show_settings || (self.selected_category.is_some() && !self.needs_setup())).then(|| self.render_sidebar(cx));
    let main = v_flex().flex_1().h_full().min_w_0().min_h_0().overflow_hidden().child(self.render_main(window, cx));
    let body = h_flex().flex_1().min_h_0().child(self.render_rail(cx)).children(sidebar).child(main);
    v_flex()
      .size_full()
      .bg(theme.background)
      .text_color(theme.foreground)
      .text_size(FONT_SIZE)
      // The title bar is the drag area for moving the window.
      .child(TitleBar::new().h(TITLE_BAR_HEIGHT).pl(px(96.)).bg(c.rail).border_b_1().border_color(c.border))
      .child(body)
  }
}

impl Workspace {
  fn render_main(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
    let content = if self.show_settings {
      self.render_settings(cx).into_any_element()
    } else if self.selected_category.is_some() {
      self.render_category_main(cx)
    } else {
      self.render_home(window, cx)
    };
    v_flex().id("main").flex_1().min_w_0().min_h_0().overflow_hidden().child(content)
  }
}
