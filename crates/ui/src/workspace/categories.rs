//! Categories: the groups in the left column. Each has a name, an iOS app and an Android package.

use super::*;
use appforge_storage::Category;
use gpui_kit::component::{
  button::{Button, ButtonVariants as _},
  h_flex,
  input::Input,
  v_flex,
};

/// The platform of a category whose details show.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Platform {
  #[default]
  Ios,
  Android,
}

impl Workspace {
  /// The open category.
  pub(crate) fn category(&self) -> Option<&Category> {
    let id = self.selected_category.as_ref()?;
    self.settings.categories.iter().find(|category| &category.id == id)
  }

  /// Opens a category on its iOS side, with its app when one is chosen and App Store Connect is connected.
  pub(crate) fn select_category(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
    self.show_settings = false;
    self.editing_category = false;
    self.platform = Platform::Ios;
    let app = self.settings.categories.iter().find(|category| category.id == id).and_then(|category| category.ios_app_id.clone());
    self.selected_category = Some(id);
    if let (Some(app), Load::Ready(_)) = (app, &self.apps) {
      self.select_app(app, window, cx);
    }
    cx.notify();
  }

  /// The home page: every iOS app of the connected account.
  pub(crate) fn show_home(&mut self, cx: &mut Context<Self>) {
    self.show_settings = false;
    self.selected_category = None;
    self.editing_category = false;
    cx.notify();
  }

  pub(crate) fn open_connections(&mut self, cx: &mut Context<Self>) {
    self.show_settings = true;
    self.settings_page = SettingsPage::Connections;
    cx.notify();
  }

  pub(crate) fn set_platform(&mut self, platform: Platform, cx: &mut Context<Self>) {
    self.platform = platform;
    self.editing_category = false;
    cx.notify();
  }

  /// Adds a category and opens it. An empty name is refused with a notification.
  pub(crate) fn create_category(&mut self, name: &str, ios_app_id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
    let name = name.trim();
    if name.is_empty() {
      Self::error(window, cx, tr(self.settings.language, "enterACategoryName"));
      return;
    }
    let id = format!("category-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos());
    self.settings.categories.push(Category { id: id.clone(), name: name.to_owned(), ios_app_id, android_package: String::new() });
    self.save_settings(window, cx);
    self.select_category(id, window, cx);
  }

  /// Chooses the iOS app of the open category.
  pub(crate) fn link_ios_app(&mut self, app_id: String, window: &mut Window, cx: &mut Context<Self>) {
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.ios_app_id = Some(app_id.clone());
    }
    self.save_settings(window, cx);
    self.select_app(app_id, window, cx);
  }

  /// A card of the home page: the category of that app, or a new one named after it.
  pub(crate) fn open_app_category(&mut self, app_id: String, window: &mut Window, cx: &mut Context<Self>) {
    if let Some(category) = self.settings.categories.iter().find(|category| category.ios_app_id.as_ref() == Some(&app_id)) {
      let id = category.id.clone();
      self.select_category(id, window, cx);
      return;
    }
    let name = self.app_list().iter().find(|app| app.id == app_id).map(|app| app.name.clone()).unwrap_or_default();
    self.create_category(&name, Some(app_id), window, cx);
  }

  /// Opens the edit page of the open category with its current values in the fields.
  pub(crate) fn edit_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let Some(category) = self.category().cloned() else { return };
    set_input(&self.category_name, &category.name, window, cx);
    set_input(&self.category_package, &category.android_package, window, cx);
    self.editing_category = true;
    cx.notify();
  }

  pub(crate) fn save_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let name = read_input(&self.category_name, cx);
    if name.trim().is_empty() {
      Self::error(window, cx, tr(self.settings.language, "enterACategoryName"));
      return;
    }
    let package = read_input(&self.category_package, cx);
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.name = name.trim().to_owned();
      category.android_package = package.trim().to_owned();
    }
    self.save_settings(window, cx);
    self.editing_category = false;
    cx.notify();
  }

  /// Lets the user pick another iOS app for the open category.
  pub(crate) fn unlink_ios_app(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.ios_app_id = None;
    }
    self.save_settings(window, cx);
    self.editing_category = false;
    self.platform = Platform::Ios;
    cx.notify();
  }

  fn delete_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let Some(id) = self.selected_category.take() else { return };
    self.settings.categories.retain(|category| category.id != id);
    self.save_settings(window, cx);
    self.editing_category = false;
    cx.notify();
  }

  /// Asks before the open category is deleted. Its apps stay at Apple and Google; only the group goes.
  pub(crate) fn confirm_delete_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let Some(category) = self.category() else { return };
    let l = self.settings.language;
    let (name, workspace) = (category.name.clone(), cx.entity());
    window.open_dialog(cx, move |dialog, _, _| {
      let workspace = workspace.clone();
      let footer = h_flex()
        .justify_end()
        .gap_2()
        .w_full()
        .child(Button::new("delete-category-cancel").label(tr(l, "cancel")).outline().on_click(|_, window, cx| window.close_dialog(cx)))
        .child(Button::new("delete-category-confirm").label(tr(l, "deleteCategory")).danger().on_click(move |_, window, cx| {
          window.close_dialog(cx);
          workspace.update(cx, |this, cx| this.delete_category(window, cx));
        }));
      dialog.title(trf(l, "deleteCategoryNamed", &[&name])).child(tr(l, "deleteCategoryText")).footer(footer)
    });
  }

  /// Asks for the name of a new category. The logo is chosen later, on its edit page.
  pub(crate) fn open_new_category_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let input = cx.new(|cx| InputState::new(window, cx).placeholder(tr(l, "categoryName")));
    let workspace = cx.entity();
    window.open_dialog(cx, move |dialog, _, _| {
      let (workspace, field) = (workspace.clone(), input.clone());
      let footer = h_flex()
        .justify_end()
        .gap_2()
        .w_full()
        .child(Button::new("new-category-cancel").label(tr(l, "cancel")).outline().on_click(|_, window, cx| window.close_dialog(cx)))
        .child(Button::new("new-category-create").label(tr(l, "create")).primary().on_click(move |_, window, cx| {
          let name = read_input(&field, cx);
          if name.trim().is_empty() {
            Workspace::error(window, cx, tr(l, "enterACategoryName"));
            return;
          }
          window.close_dialog(cx);
          workspace.update(cx, |this, cx| this.create_category(&name, None, window, cx));
        }));
      dialog.title(tr(l, "newCategory")).child(v_flex().gap_2().child(Input::new(&input))).footer(footer)
    });
  }
}
