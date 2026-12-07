//! What the AI chat is told about the window: the screen that is open, the product, and the text as it is typed right now.

use super::*;

impl Workspace {
  /// A plain-text description of what the user sees, built again for every message so it is never stale.
  /// It holds names, folder paths and the listing text, never keys or secrets.
  pub(super) fn screen_context(&self, cx: &App) -> String {
    let mut lines = vec![format!("Interface language: {:?}.", self.settings.language)];
    lines.push(format!(
      "Connections: App Store Connect {}, Google Play {}.",
      if self.settings.apple.is_some() { "connected" } else { "not connected" },
      if self.settings.google.is_some() { "connected" } else { "not connected" }
    ));
    if self.show_settings {
      lines.push(format!("The user is in Settings, on the \"{}\" page.", self.settings_page.label()));
      return lines.join("\n");
    }
    let Some(category) = self.category() else {
      let names: Vec<&str> = self.settings.categories.iter().filter(|category| !category.removed).map(|category| category.name.as_str()).collect();
      lines.push(format!(
        "The user is on the home page, which lists their products: {}.",
        if names.is_empty() { "none yet".to_owned() } else { names.join(", ") }
      ));
      return lines.join("\n");
    };
    let screen = if !category.setup_done {
      "the setup of a new product (choosing the project folders)"
    } else if self.editing_category {
      "the edit page of the product (name, project folders, bundle id and package name)"
    } else {
      "the store details form (app name, short description, full description and header image for each store)"
    };
    lines.push(format!("The user has the product \"{}\" open, on {screen}.", category.name));
    let folder = |folder: &Option<std::path::PathBuf>| folder.as_ref().map_or("none".to_owned(), |path| path.display().to_string());
    lines.push(format!("Project folder iOS: {}. Project folder Android: {}.", folder(&category.ios_folder), folder(&category.android_folder)));
    lines.push(format!("Bundle id: {}. Package name: {}.", or_none(&category.ios.app_id), or_none(&category.android.app_id)));
    for platform in [Platform::Ios, Platform::Android] {
      let form = self.listings.of(platform);
      let saved = match platform {
        Platform::Ios => &category.ios,
        Platform::Android => &category.android,
      };
      // What is in the fields now, which may not be saved yet.
      let (name, short, description) = (read_input(&form.name, cx), read_input(&form.short_description, cx), read_area(&form.description, cx));
      let unsaved = name != saved.name || short != saved.short_description || description != saved.description;
      lines.push(format!(
        "{} listing in the form{}: name \"{name}\" ({}/30); short description \"{short}\" ({}/{}); full description \"{description}\" ({}/4000). Header image: {}.",
        platform.label(),
        if unsaved { " (has unsaved edits)" } else { "" },
        name.chars().count(),
        short.chars().count(),
        crate::listing_view::short_description_limit(platform),
        description.chars().count(),
        if saved.header_image.is_some() { "chosen" } else { "none" },
      ));
    }
    lines.join("\n")
  }
}

fn or_none(text: &str) -> &str {
  if text.is_empty() {
    "none"
  } else {
    text
  }
}
