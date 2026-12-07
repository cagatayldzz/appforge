//! The screens of a category: the home grid, the store listing of each platform and the edit page.
//!
//! The listing holds what App Store Connect and Google Play both require: the name, a short description, the full
//! description and a header image.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE, FONT_SIZE_SM},
  widgets::{app_avatar, area_field, card, centered_with_width, list_row, required, text_field, ACTIVITY_BAR_WIDTH},
  workspace::{Platform, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle},
    h_flex,
    scroll::ScrollableElement as _,
    v_flex, Icon, IconName, Selectable as _, Sizable as _,
  },
  *,
};

/// The most each store allows in the name and the full description.
const NAME_LIMIT: usize = 30;
const DESCRIPTION_LIMIT: usize = 4000;

/// The short description is the subtitle on the App Store (30 characters) and the short description on Google Play (80).
fn short_description_limit(platform: Platform) -> usize {
  match platform {
    Platform::Ios => 30,
    Platform::Android => 80,
  }
}

impl Workspace {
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
          .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).child(category.name.clone()))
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

  /// What shows in the main area while a category is open: its listing, or its edit page.
  pub(crate) fn render_category_main(&mut self, cx: &mut Context<Self>) -> AnyElement {
    if self.editing_category {
      self.render_category_edit(cx).into_any_element()
    } else {
      self.render_listing(cx).into_any_element()
    }
  }

  /// The sidebar of a category: its name with an edit button, then a row for each platform.
  pub(crate) fn category_sidebar_content(&mut self, cx: &mut Context<Self>) -> (AnyElement, Vec<AnyElement>) {
    let l = self.settings.language;
    let name = self.category().map(|category| category.name.clone()).unwrap_or_default();
    let editing = self.editing_category;
    let header = h_flex()
      .h_10()
      .px_4()
      .gap_2()
      .flex_none()
      .items_center()
      .justify_between()
      .child(div().flex_1().min_w_0().truncate().text_size(FONT_SIZE).font_weight(FontWeight::SEMIBOLD).child(name))
      .child(
        Button::new("edit-category")
          .icon(Icon::new(IconName::Settings))
          .ghost()
          .small()
          .selected(editing)
          .tooltip(tr(l, "editCategory"))
          .on_click(cx.listener(|this, _, window, cx| this.edit_category(window, cx))),
      )
      .into_any_element();
    let rows = [(Platform::Ios, "ios"), (Platform::Android, "android")]
      .into_iter()
      .map(|(platform, label)| {
        list_row(SharedString::from(format!("platform-{label}")), self.platform == platform && !editing, cx)
          .py_2()
          .child(tr(l, label))
          .on_click(cx.listener(move |this, _, window, cx| this.set_platform(platform, window, cx)))
          .into_any_element()
      })
      .collect();
    (header, rows)
  }

  /// The four fields both stores require, for the platform that shows.
  fn render_listing(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let platform = self.platform;
    let header_image = self.current_listing().and_then(|listing| listing.header_image.clone());
    let image_hint = match platform {
      Platform::Ios => tr(l, "headerImageHintIos"),
      Platform::Android => tr(l, "headerImageHintAndroid"),
    };
    let preview = match &header_image {
      Some(path) => div()
        .w_full()
        .h_40()
        .rounded_md()
        .overflow_hidden()
        .border_1()
        .border_color(c.border)
        .child(img(path.clone()).size_full().object_fit(ObjectFit::Contain))
        .into_any_element(),
      None => div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "noImageChosen")).into_any_element(),
    };
    let image_actions = h_flex()
      .gap_2()
      .child(
        Button::new("choose-header-image")
          .icon(Icon::new(IconName::Plus))
          .label(tr(l, if header_image.is_some() { "chooseAnotherImage" } else { "chooseImage" }))
          .outline()
          .on_click(cx.listener(|this, _, window, cx| this.choose_header_image(window, cx))),
      )
      .children(header_image.is_some().then(|| {
        Button::new("clear-header-image")
          .label(tr(l, "remove"))
          .ghost()
          .on_click(cx.listener(|this, _, window, cx| this.clear_header_image(window, cx)))
      }));
    let image = card(tr(l, "headerImage"), Some(image_hint), None, v_flex().gap_3().child(preview).child(image_actions), &c);
    let form = v_flex()
      .w_full()
      .py_6()
      .gap_4()
      .child(text_field(required(tr(l, "appName")), &self.listing.name, Some(NAME_LIMIT), cx))
      .child(text_field(required(tr(l, "shortDescription")), &self.listing.short_description, Some(short_description_limit(platform)), cx))
      .child(area_field(required(tr(l, "fullDescription")), &self.listing.description, Some(DESCRIPTION_LIMIT), cx))
      .child(image)
      .child(h_flex().child(
        Button::new("save-listing").label(tr(l, "save")).primary().on_click(cx.listener(|this, _, window, cx| this.save_listing(window, cx))),
      ));
    v_flex().id("listing").flex_1().min_h_0().overflow_y_scrollbar().child(centered_with_width(form, rems(48.)))
  }

  /// The edit page: the name of the category, and deleting it.
  fn render_category_edit(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let body = v_flex().py_6().gap_4().child(text_field(tr(l, "categoryName"), &self.category_name, None, cx)).child(
      h_flex()
        .justify_between()
        .child(
          Button::new("save-category").label(tr(l, "save")).primary().on_click(cx.listener(|this, _, window, cx| this.save_category(window, cx))),
        )
        .child(
          Button::new("delete-category")
            .label(tr(l, "deleteCategory"))
            .danger()
            .outline()
            .on_click(cx.listener(|this, _, window, cx| this.confirm_delete_category(window, cx))),
        ),
    );
    v_flex().id("category-edit").flex_1().min_h_0().overflow_y_scrollbar().child(centered_with_width(body, rems(40.)))
  }
}
