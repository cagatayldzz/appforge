//! The screens of a category: the home grid and its sidebar.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE, FONT_SIZE_SM},
  widgets::{app_avatar, centered_with_width, list_row, ACTIVITY_BAR_WIDTH},
  workspace::{HomeFilter, Platform, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle},
    h_flex,
    menu::{ContextMenuExt as _, PopupMenu},
    scroll::ScrollableElement as _,
    select::Select,
    tab::{Tab, TabBar},
    v_flex, ActiveTheme as _, FocusableExt as _, Icon, IconName, Selectable as _, Sizable as _,
  },
  prelude::FluentBuilder as _,
  *,
};

/// The menu of a right click on a category: Delete, which asks before it deletes.
pub(crate) fn delete_menu(
  id: String,
  language: appforge_storage::Language,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
  move |menu, _, _| menu.menu_with_icon(tr(language, "deleteCategory"), IconName::Delete, Box::new(crate::DeleteCategory { id: id.clone() }))
}

/// The menu of a right click on a removed category.
fn restore_menu(id: String, language: appforge_storage::Language) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static {
  move |menu, _, _| menu.menu_with_icon(tr(language, "restoreCategory"), IconName::Undo2, Box::new(crate::RestoreCategory { id: id.clone() }))
}

/// A store logo with a check when the platform is active (it has a project folder) and a cross when it is not.
fn platform_status(platform: Platform, active: bool, c: &crate::theme::Colors) -> impl IntoElement {
  let logo = Icon::empty().path(match platform {
    Platform::Ios => crate::APPLE_ICON,
    Platform::Android => crate::ANDROID_ICON,
  });
  let (mark, color) = if active { (IconName::Check, c.success) } else { (IconName::Close, c.text_secondary) };
  h_flex().gap_1().items_center().text_color(c.text).child(logo.size_5()).child(div().text_color(color).child(Icon::new(mark).size_4()))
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
    let chat_width = if self.chat.open { crate::chat_view::CHAT_WIDTH } else { 0. };
    let available = window.viewport_size().width - px(ACTIVITY_BAR_WIDTH) - px(chat_width);
    let columns = (1..=4).rev().find(|columns| available >= window.rem_size() * (4. + 18. * f32::from(*columns))).unwrap_or(1u16);
    let filter = self.home_filter;
    let shown: Vec<_> = self
      .settings
      .categories
      .iter()
      .filter(|category| match filter {
        HomeFilter::All => true,
        HomeFilter::Active => !category.removed,
        HomeFilter::Removed => category.removed,
      })
      .collect();
    let count = shown.len();
    let cards: Vec<AnyElement> = shown
      .into_iter()
      .map(|category| {
        let id = category.id.clone();
        let removed = category.removed;
        h_flex()
          .id(SharedString::from(format!("category-card-{}", category.id)))
          .gap_3()
          .p_4()
          .items_center()
          .rounded_lg()
          .border_1()
          .border_color(c.border)
          .when(!removed, |card| card.cursor_pointer().hover(move |card| card.bg(c.hover).border_color(c.control_border)))
          .when(removed, |card| card.opacity(0.6))
          .on_action(cx.listener(|this, action: &crate::DeleteCategory, window, cx| this.confirm_delete_category(action.id.clone(), window, cx)))
          .on_action(cx.listener(|this, action: &crate::RestoreCategory, window, cx| this.restore_category(&action.id, window, cx)))
          .child(app_avatar(&category.id, &category.name, true, false, None, cx).size_10())
          .child(div().flex_1().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).child(category.name.clone()))
          .child(h_flex().gap_3().child(platform_status(Platform::Ios, category.ios_folder.is_some(), &c)).child(platform_status(
            Platform::Android,
            category.android_folder.is_some(),
            &c,
          )))
          .on_click(cx.listener({
            let id = id.clone();
            move |this, _, window, cx| {
              if !this.settings.categories.iter().any(|category| category.id == id && category.removed) {
                this.select_category(id.clone(), window, cx)
              }
            }
          }))
          .context_menu(
            move |menu, window, cx| {
              if removed {
                restore_menu(id.clone(), l)(menu, window, cx)
              } else {
                delete_menu(id.clone(), l)(menu, window, cx)
              }
            },
          )
          .into_any_element()
      })
      .collect();
    let heading = h_flex()
      .w_full()
      .justify_between()
      .items_start()
      .child(
        v_flex()
          .gap_1()
          .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(tr(l, "categories")))
          .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(trf(l, "categoriesCount", &[&count.to_string()]))),
      )
      .child(new_category);
    let tabs = TabBar::new("home-filter")
      .segmented()
      .selected_index(match filter {
        HomeFilter::All => 0,
        HomeFilter::Active => 1,
        HomeFilter::Removed => 2,
      })
      .child(Tab::new().label(tr(l, "filterAll")))
      .child(Tab::new().label(tr(l, "filterActive")))
      .child(Tab::new().label(tr(l, "filterRemoved")))
      .on_click({
        let workspace = cx.entity();
        move |index, _, cx| {
          let filter = [HomeFilter::All, HomeFilter::Active, HomeFilter::Removed][(*index).min(2)];
          workspace.update(cx, |this, cx| {
            this.home_filter = filter;
            cx.notify();
          });
        }
      });
    v_flex()
      .id("home-categories")
      .flex_1()
      .min_h_0()
      .overflow_y_scrollbar()
      .child(centered_with_width(
        v_flex().w_full().py_6().gap_4().child(heading).child(h_flex().child(tabs)).child(div().grid().grid_cols(columns).gap_4().children(cards)),
        rems(96.),
      ))
      .into_any_element()
  }

  /// What shows in the main area while a category is open: its listing, or its edit page.
  pub(crate) fn render_category_main(&mut self, cx: &mut Context<Self>) -> AnyElement {
    if self.needs_setup() {
      self.render_setup(cx).into_any_element()
    } else if self.editing_category {
      self.render_category_edit(cx).into_any_element()
    } else {
      self.render_listing(cx).into_any_element()
    }
  }

  /// The sidebar of a category, kept compact: its name with an edit button, and a menu to choose the platform.
  pub(crate) fn category_sidebar_content(&mut self, cx: &mut Context<Self>) -> (AnyElement, Vec<AnyElement>) {
    let l = self.settings.language;
    if self.needs_setup() {
      return (self.setup_sidebar_header(cx), Vec::new());
    }
    let c = colors(cx);
    let (id, name, ios, android) = self
      .category()
      .map(|category| (category.id.clone(), category.name.clone(), category.ios_folder.is_some(), category.android_folder.is_some()))
      .unwrap_or_default();
    let header = h_flex()
      .px_3()
      .py_3()
      .gap_2()
      .flex_none()
      .items_center()
      .child(app_avatar(&id, &name, true, false, None, cx).size_9())
      .child(
        v_flex()
          .flex_1()
          .min_w_0()
          .gap_0p5()
          .child(div().truncate().text_size(FONT_SIZE).font_weight(FontWeight::SEMIBOLD).child(name))
          .child(h_flex().gap_2().child(platform_status(Platform::Ios, ios, &c)).child(platform_status(Platform::Android, android, &c))),
      )
      .child(
        Button::new("edit-category")
          .icon(Icon::new(IconName::Settings))
          .ghost()
          .small()
          .selected(self.editing_category)
          .tooltip(tr(l, "editCategory"))
          .on_click(cx.listener(|this, _, window, cx| this.edit_category(window, cx))),
      )
      .into_any_element();
    // The menu draws its own border in the "focused" colour while it has focus, so it is drawn here instead and stays calm.
    let select = div()
      .mb_2()
      .rounded_md()
      .border_1()
      .border_color(c.border)
      .bg(cx.theme().background)
      .child(Select::new(&self.platform_select).small().appearance(false).focus_ring(false))
      .into_any_element();
    let store_details = list_row("category-page-store-details", !self.editing_category, cx)
      .py_2()
      .gap_2()
      .child(Icon::new(IconName::Globe).size_4())
      .child(tr(l, "storeDetails"))
      .on_click(cx.listener(|this, _, window, cx| {
        let platform = this.platform;
        this.set_platform(platform, window, cx)
      }))
      .into_any_element();
    (header, vec![select, store_details])
  }
}
