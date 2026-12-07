//! The left side of the window: the activity bar (home, categories, Settings) and the sidebar (the platforms of a category, or the pages of Settings).

use crate::{
  i18n::tr,
  theme::{colors, FONT_SIZE},
  widgets::{app_avatar, list_row, rail_button, ACTIVITY_BAR_WIDTH, SIDEBAR_WIDTH},
  workspace::{SettingsPage, Workspace},
};
use gpui_kit::{
  component::{h_flex, menu::ContextMenuExt as _, scroll::ScrollableElement as _, tooltip::Tooltip, v_flex, IconName},
  prelude::FluentBuilder as _,
  *,
};

impl Workspace {
  /// The strip on the far left: home, one avatar per category, a button to add a category, and Settings at the bottom.
  pub(crate) fn render_rail(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let c = colors(cx);
    let l = self.settings.language;
    let workspace = cx.entity();
    let home = {
      let workspace = workspace.clone();
      let selected = !self.show_settings && self.selected_category.is_none();
      rail_button("rail-home", IconName::LayoutDashboard, tr(l, "apps"), selected, cx, move |_, _, cx| {
        workspace.update(cx, |this, cx| this.show_home(cx))
      })
    };
    let items: Vec<AnyElement> = self
      .settings
      .categories
      .iter()
      .filter(|category| !category.removed)
      .map(|category| {
        let id = category.id.clone();
        let selected = !self.show_settings && self.selected_category.as_ref() == Some(&id);
        let name: SharedString = category.name.clone().into();
        div()
          .id(SharedString::from(format!("rail-category-{}", category.id)))
          .group("rail-category")
          .flex_none()
          .rounded_md()
          .cursor_pointer()
          .child(
            app_avatar(&category.id, &category.name, selected, true, None, cx)
              .size_10()
              .when(!selected, |avatar| avatar.group_hover("rail-category", move |style| style.border_color(c.control_border))),
          )
          .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
          .on_action(cx.listener(|this, action: &crate::DeleteCategory, window, cx| this.confirm_delete_category(action.id.clone(), window, cx)))
          .on_click(cx.listener({
            let id = id.clone();
            move |this, _, window, cx| this.select_category(id.clone(), window, cx)
          }))
          .context_menu(crate::category_view::delete_menu(id, l))
          .into_any_element()
      })
      .collect();
    let add = rail_button("rail-add-category", IconName::Plus, tr(l, "newCategory"), false, cx, {
      let workspace = workspace.clone();
      move |_, window, cx| workspace.update(cx, |this, cx| this.open_new_category_dialog(window, cx))
    });
    let settings = rail_button("rail-settings", IconName::Settings, tr(l, "settings"), self.show_settings, cx, move |_, _, cx| {
      workspace.update(cx, |this, cx| {
        this.show_settings = true;
        cx.notify();
      })
    });
    v_flex()
      .w(px(ACTIVITY_BAR_WIDTH))
      .h_full()
      .flex_none()
      .items_center()
      .py_2()
      .gap_2()
      .bg(c.rail)
      .border_r_1()
      .border_color(c.border)
      .child(home)
      .child(v_flex().id("rail-categories").flex_1().min_h_0().items_center().gap_2().overflow_y_scrollbar().children(items).child(add))
      .child(settings)
  }

  /// The column next to the activity bar: the platforms of the open category, or the pages of Settings.
  pub(crate) fn render_sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let c = colors(cx);
    let l = self.settings.language;
    let footer = (!self.show_settings && !self.needs_setup() && !self.editing_category).then(|| self.listing_buttons(cx));
    let (header, rows) = if self.show_settings {
      let title = h_flex()
        .h_10()
        .px_4()
        .flex_none()
        .items_center()
        .child(div().text_size(FONT_SIZE).font_weight(FontWeight::SEMIBOLD).child(tr(l, "settings")))
        .into_any_element();
      (title, self.settings_rows(cx))
    } else {
      self.category_sidebar_content(cx)
    };
    v_flex()
      .w(px(SIDEBAR_WIDTH))
      .h_full()
      .flex_none()
      .bg(c.surface)
      .border_r_1()
      .border_color(c.border)
      .child(header)
      .child(v_flex().id("sidebar-list").flex_1().min_h_0().px_2().pt_2().gap_0p5().overflow_y_scrollbar().children(rows))
      .children(footer)
  }

  fn settings_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
    let l = self.settings.language;
    SettingsPage::ALL
      .iter()
      .map(|page| {
        let page = *page;
        list_row(SharedString::from(format!("settings-page-{}", page.label())), self.settings_page == page, cx)
          .py_2()
          .child(tr(l, page.label()))
          .on_click(cx.listener(move |this, _, _, cx| {
            this.settings_page = page;
            cx.notify();
          }))
          .into_any_element()
      })
      .collect()
  }
}
