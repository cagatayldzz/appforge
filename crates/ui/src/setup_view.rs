//! The screens that ask for a category's project folders: the setup of a new category, and its edit page.

use crate::{
  i18n::tr,
  theme::{colors, FONT_SIZE_SM},
  widgets::{app_avatar, centered_with_width, text_field},
  workspace::{Platform, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    scroll::ScrollableElement as _,
    switch::Switch,
    v_flex, Icon, IconName, Sizable as _,
  },
  *,
};

impl Workspace {
  /// The edit page: the name of the category, and deleting it.
  pub(crate) fn render_category_edit(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let body = v_flex()
      .py_6()
      .gap_4()
      .child(text_field(tr(l, "categoryName"), &self.category_name, None, cx))
      .child(self.folder_rows(cx))
      .child(self.store_sources(cx))
      .child(
        h_flex()
          .justify_between()
          .child(
            Button::new("save-category").label(tr(l, "save")).primary().on_click(cx.listener(|this, _, window, cx| this.save_category(window, cx))),
          )
          .child(Button::new("delete-category").label(tr(l, "deleteCategory")).danger().outline().on_click(
            cx.listener(|this, _, window, cx| this.selected_category.clone().map_or((), |id| this.confirm_delete_category(id, window, cx))),
          )),
      );
    v_flex().id("category-edit").flex_1().min_h_0().overflow_y_scrollbar().child(centered_with_width(body, rems(40.)))
  }

  /// The folder choices: a switch for one folder shared by both apps, then a card per folder.
  pub(crate) fn folder_rows(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let Some(category) = self.category().cloned() else { return div().into_any_element() };
    let switch = h_flex()
      .w_full()
      .gap_3()
      .p_3()
      .items_center()
      .justify_between()
      .rounded_lg()
      .bg(c.surface)
      .child(
        v_flex()
          .gap_0p5()
          .child(div().font_weight(FontWeight::MEDIUM).child(tr(l, "oneFolderForBoth")))
          .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "oneFolderForBothText"))),
      )
      .child(
        Switch::new("folder-shared")
          .checked(category.folder_shared)
          .on_click(cx.listener(|this, checked: &bool, window, cx| this.set_folder_shared(*checked, window, cx))),
      );
    let cards: Vec<AnyElement> = if category.folder_shared {
      vec![self.folder_card(&[Platform::Ios, Platform::Android], "projectFolder", category.ios_folder.clone(), cx)]
    } else {
      vec![
        self.folder_card(&[Platform::Ios], "iosFolder", category.ios_folder.clone(), cx),
        self.folder_card(&[Platform::Android], "androidFolder", category.android_folder.clone(), cx),
      ]
    };
    v_flex().gap_3().child(switch).children(cards).into_any_element()
  }

  /// One folder: the logos it is for, its path (or none) and the buttons to choose or clear it.
  pub(crate) fn folder_card(
    &mut self,
    platforms: &[Platform],
    title: &'static str,
    folder: Option<std::path::PathBuf>,
    cx: &mut Context<Self>,
  ) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let platform = platforms[0];
    let logos = h_flex().gap_1().items_center().justify_center().children(platforms.iter().map(|platform| {
      Icon::empty()
        .path(match platform {
          Platform::Ios => crate::APPLE_ICON,
          Platform::Android => crate::ANDROID_ICON,
        })
        .size_5()
    }));
    let description: SharedString = folder.as_ref().map_or_else(|| tr(l, "noFolderChosen"), |path| path.display().to_string().into());
    let id = title;
    let actions = h_flex()
      .gap_2()
      .flex_none()
      .child(
        Button::new(SharedString::from(format!("choose-{id}")))
          .label(tr(l, if folder.is_some() { "chooseAnotherFolder" } else { "chooseFolder" }))
          .outline()
          .small()
          .on_click(cx.listener(move |this, _, window, cx| this.choose_folder(platform, window, cx))),
      )
      .children(folder.is_some().then(|| {
        Button::new(SharedString::from(format!("clear-{id}")))
          .icon(Icon::new(IconName::Close))
          .ghost()
          .small()
          .tooltip(tr(l, "remove"))
          .on_click(cx.listener(move |this, _, window, cx| this.set_folder(platform, None, window, cx)))
      }));
    h_flex()
      .w_full()
      .gap_3()
      .p_3()
      .items_center()
      .rounded_lg()
      .border_1()
      .border_color(c.border)
      .child(div().w_16().h_10().flex().flex_none().items_center().justify_center().rounded_md().bg(c.hover).text_color(c.text).child(logos))
      .child(
        v_flex()
          .flex_1()
          .min_w_0()
          .gap_0p5()
          .child(div().font_weight(FontWeight::MEDIUM).child(tr(l, title)))
          .child(div().truncate().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(description)),
      )
      .child(actions)
      .into_any_element()
  }

  /// The sidebar of a new category: its avatar and name, and what the screen on the right asks for.
  pub(crate) fn setup_sidebar_header(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let (id, name) = self.category().map(|category| (category.id.clone(), category.name.clone())).unwrap_or_default();
    v_flex()
      .w_full()
      .flex_none()
      .gap_3()
      .p_4()
      .child(app_avatar(&id, &name, true, false, None, cx).size_12().text_size(rems(1.25)))
      .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(name))
      .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "setupText")))
      .into_any_element()
  }

  /// The screen of a new category: the project folders and the Complete button.
  pub(crate) fn render_setup(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let body = v_flex().w_full().py_6().gap_4().child(self.folder_rows(cx)).child(
      Button::new("complete-setup")
        .icon(Icon::new(IconName::Check))
        .label(tr(l, "complete"))
        .primary()
        .w_full()
        .on_click(cx.listener(|this, _, window, cx| this.complete_setup(window, cx))),
    );
    v_flex().id("category-setup").flex_1().min_h_0().overflow_y_scrollbar().child(centered_with_width(body, rems(40.)))
  }
}
