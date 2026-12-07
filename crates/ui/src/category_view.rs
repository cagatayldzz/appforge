//! The screens of a category: its header with the platform switch, the edit page, and the iOS and Android sides.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE, FONT_SIZE_SM},
  widgets::{app_avatar, centered_with_width, setting_row, text_field, ACTIVITY_BAR_WIDTH},
  workspace::{Load, Platform, Workspace},
};
use appforge_storage::Category;
use gpui_kit::{
  component::{
    button::{Button, ButtonGroup, ButtonVariants as _},
    empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle},
    h_flex,
    scroll::ScrollableElement as _,
    spinner::Spinner,
    tag::Tag,
    v_flex, Icon, IconName, Selectable as _, Sizable as _,
  },
  *,
};

impl Workspace {
  /// The top of the sidebar of a category: its avatar and name, an edit button and the iOS / Android switch.
  pub(crate) fn category_header(&self, category: &Category, cx: &mut Context<Self>) -> AnyElement {
    let c = colors(cx);
    let l = self.settings.language;
    let platform = self.platform;
    let switch = ButtonGroup::new("category-platform")
      .outline()
      .small()
      .w_full()
      .child(Button::new("platform-ios").label(tr(l, "ios")).selected(platform == Platform::Ios && !self.editing_category))
      .child(Button::new("platform-android").label(tr(l, "android")).selected(platform == Platform::Android && !self.editing_category))
      .on_click(cx.listener(|this, selected: &Vec<usize>, _, cx| {
        let platform = if selected.contains(&1) { Platform::Android } else { Platform::Ios };
        this.set_platform(platform, cx);
      }));
    v_flex()
      .w_full()
      .flex_none()
      .gap_3()
      .p_4()
      .border_b_1()
      .border_color(c.border)
      .child(
        h_flex()
          .gap_3()
          .items_center()
          .child(app_avatar(&category.id, &category.name, true, false, None, cx).size_10())
          .child(div().flex_1().min_w_0().truncate().text_size(FONT_SIZE).font_weight(FontWeight::SEMIBOLD).child(category.name.clone()))
          .child(
            Button::new("edit-category")
              .icon(Icon::new(IconName::Settings))
              .ghost()
              .small()
              .selected(self.editing_category)
              .tooltip(tr(l, "editCategory"))
              .on_click(cx.listener(|this, _, window, cx| this.edit_category(window, cx))),
          ),
      )
      .child(switch)
      .into_any_element()
  }

  /// What shows in the main area while a category is open.
  pub(crate) fn render_category_main(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
    let Some(category) = self.category().cloned() else { return div().into_any_element() };
    if self.editing_category {
      return self.render_category_edit(&category, cx).into_any_element();
    }
    match self.platform {
      Platform::Ios => self.render_category_ios(&category, window, cx),
      Platform::Android => self.render_category_android(&category, cx),
    }
  }

  fn render_category_ios(&mut self, category: &Category, window: &Window, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    if self.client.is_none() {
      return self.connect_prompt(tr(l, "iosNotConnected"), tr(l, "iosNotConnectedText"), cx);
    }
    let Some(app_id) = &category.ios_app_id else {
      // No app yet: the grid of apps is the way to choose one.
      return self.render_apps(window, cx).into_any_element();
    };
    match (&self.apps, self.selected_app().filter(|app| &app.id == app_id)) {
      (Load::Ready(_), Some(app)) => self.render_detail(app, crate::widgets::has_room_for_columns(window), cx).into_any_element(),
      (Load::Ready(_), None) => self.render_message(tr(l, "appNotFound"), tr(l, "appNotFoundText"), cx).into_any_element(),
      (Load::Failed(message), _) => self.render_message(tr(l, "couldNotLoadYour"), message.clone(), cx).into_any_element(),
      _ => v_flex().flex_1().items_center().justify_center().child(Spinner::new()).into_any_element(),
    }
  }

  /// The Android side: the Google Play connection and the package name. Its detail pages are not built yet.
  fn render_category_android(&mut self, category: &Category, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    if self.settings.google.is_none() {
      return self.connect_prompt(tr(l, "androidNotConnected"), tr(l, "androidNotConnectedText"), cx);
    }
    let text =
      if category.android_package.is_empty() { tr(l, "androidNoPackage") } else { trf(l, "androidComingSoon", &[&category.android_package]) };
    self.render_message(tr(l, "androidApp"), text, cx).into_any_element()
  }

  /// The home page: one card per category, each opening that category.
  pub(crate) fn render_home(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let new_category = Button::new("home-new-category")
      .icon(Icon::new(IconName::Plus))
      .label(tr(l, "newCategory"))
      .primary()
      .on_click(cx.listener(|this, _, window, cx| this.open_new_category_dialog(window, cx)));
    if self.settings.categories.is_empty() {
      return div()
        .flex_1()
        .flex()
        .p_8()
        .child(
          Empty::new()
            .header(
              EmptyHeader::new()
                .media(EmptyMedia::new().child(Icon::new(IconName::LayoutDashboard)))
                .title(EmptyTitle::new().child(tr(l, "noCategories")))
                .description(EmptyDescription::new().child(tr(l, "noCategoriesText"))),
            )
            .content(EmptyContent::new().child(new_category)),
        )
        .into_any_element();
    }
    let available = window.viewport_size().width - px(ACTIVITY_BAR_WIDTH);
    let columns = (1..=4).rev().find(|columns| available >= window.rem_size() * (4. + 18. * f32::from(*columns))).unwrap_or(1u16);
    let cards: Vec<AnyElement> = self
      .settings
      .categories
      .iter()
      .map(|category| {
        let id = category.id.clone();
        h_flex()
          .id(SharedString::from(format!("category-card-{}", category.id)))
          .gap_3()
          .p_4()
          .items_center()
          .rounded_lg()
          .border_1()
          .border_color(c.border)
          .cursor_pointer()
          .hover(move |card| card.bg(c.hover).border_color(c.control_border))
          .child(app_avatar(&category.id, &category.name, true, false, None, cx).size_10())
          .child(
            v_flex().flex_1().min_w_0().gap_1().child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(category.name.clone())).child(
              h_flex()
                .gap_1p5()
                .children(category.ios_app_id.is_some().then(|| Tag::secondary().small().child(tr(l, "ios"))))
                .children((!category.android_package.is_empty()).then(|| Tag::secondary().small().child(tr(l, "android")))),
            ),
          )
          .on_click(cx.listener(move |this, _, window, cx| this.select_category(id.clone(), window, cx)))
          .into_any_element()
      })
      .collect();
    let heading = h_flex()
      .w_full()
      .justify_between()
      .items_start()
      .child(v_flex().gap_1().child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(tr(l, "categories"))).child(
        div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(trf(l, "categoriesCount", &[&self.settings.categories.len().to_string()])),
      ))
      .child(new_category);
    v_flex()
      .id("home-categories")
      .flex_1()
      .min_h_0()
      .overflow_y_scrollbar()
      .child(centered_with_width(
        v_flex().w_full().py_6().gap_4().child(heading).child(div().grid().grid_cols(columns).gap_4().children(cards)),
        rems(96.),
      ))
      .into_any_element()
  }

  /// An empty page that says a connection is missing and opens Settings on it.
  fn connect_prompt(&self, title: SharedString, text: SharedString, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let open =
      Button::new("open-connections").label(tr(l, "openConnections")).primary().on_click(cx.listener(|this, _, _, cx| this.open_connections(cx)));
    div()
      .flex_1()
      .flex()
      .p_8()
      .child(
        Empty::new()
          .header(
            EmptyHeader::new()
              .media(EmptyMedia::new().child(Icon::new(IconName::Settings)))
              .title(EmptyTitle::new().child(title))
              .description(EmptyDescription::new().child(text)),
          )
          .content(EmptyContent::new().child(open)),
      )
      .into_any_element()
  }

  /// The edit page: name, iOS app, Android package, and deleting the category.
  fn render_category_edit(&mut self, category: &Category, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let app_name = category.ios_app_id.as_ref().and_then(|id| self.app_list().iter().find(|app| &app.id == id).map(|app| app.name.clone()));
    let ios_text = match (&category.ios_app_id, app_name) {
      (_, Some(name)) => name.into(),
      (Some(_), None) => tr(l, "appNotFound"),
      (None, None) => tr(l, "noIosAppChosen"),
    };
    let ios_button = Button::new("unlink-ios")
      .label(if category.ios_app_id.is_some() { tr(l, "chooseAnotherApp") } else { tr(l, "chooseAnApp") })
      .outline()
      .on_click(cx.listener(|this, _, window, cx| this.unlink_ios_app(window, cx)));
    let body = v_flex()
      .gap_4()
      .child(text_field(tr(l, "categoryName"), &self.category_name, None, cx))
      .child(setting_row(tr(l, "iosApp"), Some(ios_text), ios_button, cx))
      .child(text_field(tr(l, "androidPackage"), &self.category_package, None, cx))
      .child(
        h_flex()
          .justify_between()
          .child(h_flex().gap_2().child(
            Button::new("save-category").label(tr(l, "save")).primary().on_click(cx.listener(|this, _, window, cx| this.save_category(window, cx))),
          ))
          .child(
            Button::new("delete-category")
              .label(tr(l, "deleteCategory"))
              .danger()
              .outline()
              .on_click(cx.listener(|this, _, window, cx| this.confirm_delete_category(window, cx))),
          ),
      );
    v_flex().id("category-edit").flex_1().min_h_0().overflow_y_scrollbar().child(centered_with_width(
      v_flex().py_6().gap_4().child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(tr(l, "editCategory"))).child(body),
      rems(40.),
    ))
  }
}
