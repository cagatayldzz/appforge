//! Categories: the groups in the left column. Each has a name, an iOS app and an Android package.

use super::*;
use crate::forms::{read_area, set_area};
use appforge_storage::{Category, StoreListing};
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

impl Platform {
  /// The name in the platform menu. Both stores' names are the same in every language.
  pub const fn label(self) -> &'static str {
    match self {
      Platform::Ios => "iOS",
      Platform::Android => "Android",
    }
  }

  pub(crate) fn index(self) -> usize {
    match self {
      Platform::Ios => 0,
      Platform::Android => 1,
    }
  }
}

impl Workspace {
  /// The open category.
  pub(crate) fn category(&self) -> Option<&Category> {
    let id = self.selected_category.as_ref()?;
    self.settings.categories.iter().find(|category| &category.id == id)
  }

  /// The listing of the open category on `platform`.
  pub(crate) fn listing_of(&self, platform: Platform) -> Option<&StoreListing> {
    let category = self.category()?;
    Some(match platform {
      Platform::Ios => &category.ios,
      Platform::Android => &category.android,
    })
  }

  /// Puts the saved listing of each platform into its fields.
  pub(crate) fn fill_listing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    for platform in [Platform::Ios, Platform::Android] {
      let Some(listing) = self.listing_of(platform).cloned() else { return };
      let form = self.listings.of(platform);
      set_input(&form.name, &listing.name, window, cx);
      set_input(&form.short_description, &listing.short_description, window, cx);
      set_area(&form.description, &listing.description, window, cx);
      set_input(&form.app_id, &listing.app_id, window, cx);
    }
  }

  /// Opens a category.
  pub(crate) fn select_category(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
    self.show_settings = false;
    self.editing_category = false;
    self.selected_category = Some(id);
    self.fill_listing(window, cx);
    self.load_history(window, cx);
    cx.notify();
  }

  /// The home page: every category.
  pub(crate) fn show_home(&mut self, cx: &mut Context<Self>) {
    self.show_settings = false;
    self.selected_category = None;
    self.editing_category = false;
    cx.notify();
  }
  /// Adds a category and opens it. An empty name is refused with a notification.
  pub(crate) fn create_category(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
    let name = name.trim();
    if name.is_empty() {
      Self::error(window, cx, tr(self.settings.language, "enterACategoryName"));
      return;
    }
    let id = format!("category-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
    self.settings.categories.push(Category { id: id.clone(), name: name.to_owned(), ..Default::default() });
    self.save_settings(window, cx);
    self.select_category(id, window, cx);
  }

  /// Opens the edit page of the open category with its name in the field.
  pub(crate) fn edit_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let Some(name) = self.category().map(|category| category.name.clone()) else { return };
    set_input(&self.category_name, &name, window, cx);
    self.editing_category = true;
    cx.notify();
  }

  pub(crate) fn save_category(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let name = read_input(&self.category_name, cx);
    if name.is_empty() {
      Self::error(window, cx, tr(self.settings.language, "enterACategoryName"));
      return;
    }
    // The bundle id and package name are edited on the same page. A new one is read from its store right after saving,
    // so the button does not have to be pressed too.
    let mut to_load = Vec::new();
    for platform in [Platform::Ios, Platform::Android] {
      let typed = read_input(&self.listings.of(platform).app_id, cx);
      if !typed.is_empty() && self.listing_of(platform).is_some_and(|listing| listing.app_id != typed) {
        to_load.push(platform);
      }
      self.commit_listing_fields(platform, window, cx);
    }
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.name = name;
    }
    self.save_settings(window, cx);
    self.editing_category = false;
    for platform in to_load {
      self.load_from_store(platform, window, cx);
    }
    cx.notify();
  }

  /// Save: the typed text of both platforms goes into `settings.json`.
  pub(crate) fn save_listing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.record_pending_changes(window, cx);
    for platform in [Platform::Ios, Platform::Android] {
      self.commit_listing_fields(platform, window, cx);
    }
    Self::success(window, cx, tr(self.settings.language, "listingSaved"));
  }

  /// Moves the typed text and the app id of `platform` into the settings, without a notification.
  pub(crate) fn commit_listing_fields(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    let form = self.listings.of(platform);
    let (name, short_description, description, app_id) =
      (read_input(&form.name, cx), read_input(&form.short_description, cx), read_area(&form.description, cx), read_input(&form.app_id, cx));
    self.update_listing(platform, window, cx, |listing| {
      listing.name = name;
      listing.short_description = short_description;
      listing.description = description;
      listing.app_id = app_id;
    });
  }

  /// Opens or closes the explanation of what differs between the stores under a field.
  pub(crate) fn toggle_note(&mut self, key: SharedString, cx: &mut Context<Self>) {
    match self.open_notes.iter().position(|open| *open == key) {
      Some(index) => drop(self.open_notes.remove(index)),
      None => self.open_notes.push(key),
    }
    cx.notify();
  }

  pub(super) fn update_listing(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>, change: impl FnOnce(&mut StoreListing)) {
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      change(match platform {
        Platform::Ios => &mut category.ios,
        Platform::Android => &mut category.android,
      });
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  /// Asks for the header image file of the open category and platform.
  pub(crate) fn choose_header_image(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
      files: true,
      directories: false,
      multiple: false,
      prompt: Some(tr(self.settings.language, "chooseImage")),
    });
    self.tasks.header_file = Some(cx.spawn_in(window, async move |this, cx| {
      if let Ok(Ok(Some(paths))) = receiver.await {
        if let Some(path) = paths.into_iter().next() {
          this.update_in(cx, |this, window, cx| this.update_listing(platform, window, cx, |listing| listing.header_image = Some(path))).ok();
        }
      }
    }));
  }

  pub(crate) fn clear_header_image(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    self.update_listing(platform, window, cx, |listing| listing.header_image = None);
  }

  /// Asks for the project folder of one platform of the open category.
  pub(crate) fn choose_folder(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
      files: false,
      directories: true,
      multiple: false,
      prompt: Some(tr(self.settings.language, "chooseFolder")),
    });
    self.tasks.folder_file = Some(cx.spawn_in(window, async move |this, cx| {
      if let Ok(Ok(Some(paths))) = receiver.await {
        if let Some(path) = paths.into_iter().next() {
          this.update_in(cx, |this, window, cx| this.set_folder(platform, Some(path), window, cx)).ok();
        }
      }
    }));
  }

  pub(crate) fn set_folder(&mut self, platform: Platform, folder: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      if category.folder_shared {
        category.ios_folder = folder.clone();
        category.android_folder = folder;
      } else {
        match platform {
          Platform::Ios => category.ios_folder = folder,
          Platform::Android => category.android_folder = folder,
        }
      }
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  /// Turns "both apps are in one folder" on or off. Turning it on gives both platforms the folder that is already chosen.
  pub(crate) fn set_folder_shared(&mut self, shared: bool, window: &mut Window, cx: &mut Context<Self>) {
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.folder_shared = shared;
      if shared {
        let folder = category.ios_folder.clone().or_else(|| category.android_folder.clone());
        category.ios_folder = folder.clone();
        category.android_folder = folder;
      }
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  /// Finishes the setup of a new category: its listing screen shows from now on.
  pub(crate) fn complete_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let Some(id) = self.selected_category.clone() else { return };
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.setup_done = true;
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  /// A new category has not been set up yet: its folders are asked for before the listing shows.
  pub(crate) fn needs_setup(&self) -> bool {
    self.category().is_some_and(|category| !category.setup_done)
  }

  fn delete_category(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.removed = true;
    }
    if self.selected_category.as_deref() == Some(id) {
      self.selected_category = None;
      self.editing_category = false;
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  /// Brings a removed category back to the lists.
  pub(crate) fn restore_category(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
    if let Some(category) = self.settings.categories.iter_mut().find(|category| category.id == id) {
      category.removed = false;
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  /// Always asks before a category is deleted. Its apps stay at Apple and Google; only the group goes.
  pub(crate) fn confirm_delete_category(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
    let Some(category) = self.settings.categories.iter().find(|category| category.id == id) else { return };
    let l = self.settings.language;
    let (name, workspace) = (category.name.clone(), cx.entity());
    window.open_dialog(cx, move |dialog, _, _| {
      let (workspace, id) = (workspace.clone(), id.clone());
      let footer = h_flex()
        .justify_end()
        .gap_2()
        .w_full()
        .child(Button::new("delete-category-cancel").label(tr(l, "cancel")).outline().on_click(|_, window, cx| window.close_dialog(cx)))
        .child(Button::new("delete-category-confirm").label(tr(l, "deleteCategory")).danger().on_click(move |_, window, cx| {
          window.close_dialog(cx);
          workspace.update(cx, |this, cx| this.delete_category(&id, window, cx));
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
          workspace.update(cx, |this, cx| this.create_category(&name, window, cx));
        }));
      dialog.title(tr(l, "newCategory")).child(v_flex().gap_2().child(Input::new(&input))).footer(footer)
    });
  }
}
