//! The AppForge interface: categories of iOS and Android apps, connections to App Store Connect and Google Play, browse apps, edit App Information, App Review and
//! App Privacy, and see what could get an app rejected.

mod about;
mod ai_settings;
pub(crate) mod category_view;
pub mod chat_edits;
mod chat_view;
mod connections_view;
mod forms;
mod history_view;
pub mod i18n;
mod listing_view;
mod settings_view;
mod setup_view;
mod sidebar;
mod sync_settings;
mod theme;
mod view;
mod widgets;
mod window_state;
mod workspace;

use gpui_kit::{component::Theme, *};
use serde::Deserialize;
use std::borrow::Cow;

pub use window_state::{initial_window_bounds, MIN_HEIGHT, MIN_WIDTH, TITLE_BAR_HEIGHT};
pub use workspace::Workspace;

actions!(appforge, [Quit]);

/// Bring back the removed category with this id.
#[derive(Clone, PartialEq, Eq, Deserialize, Action)]
#[action(namespace = appforge, no_json)]
pub struct RestoreCategory {
  pub id: String,
}

/// Delete the category with this id; asks for confirmation first.
#[derive(Clone, PartialEq, Eq, Deserialize, Action)]
#[action(namespace = appforge, no_json)]
pub struct DeleteCategory {
  pub id: String,
}

/// The Geist typeface (SIL Open Font License, see `assets/fonts/OFL.txt`).
const GEIST: [&[u8]; 4] = [
  include_bytes!("../assets/fonts/Geist-Regular.ttf"),
  include_bytes!("../assets/fonts/Geist-Medium.ttf"),
  include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
  include_bytes!("../assets/fonts/Geist-Bold.ttf"),
];

/// Makes Geist the interface font. Without it the system font stays, so a failure is only logged.
pub fn install_fonts(cx: &mut App) {
  match cx.text_system().add_fonts(GEIST.iter().map(|font| Cow::Borrowed(*font)).collect()) {
    Ok(()) => Theme::update(cx, |theme| theme.font_family = "Geist".into()),
    Err(error) => eprintln!("Could not load the Geist font: {error}"),
  }
}

/// The paths of the Apple and Android logos, for `Icon::empty().path(..)`.
pub(crate) const APPLE_ICON: &str = "icons/apple.svg";
pub(crate) const ANDROID_ICON: &str = "icons/android.svg";

pub struct Assets;

impl AssetSource for Assets {
  fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
    // The store logos are not in the Kit's icon set.
    match path {
      APPLE_ICON => Ok(Some(Cow::Borrowed(include_bytes!("../assets/icons/apple.svg")))),
      ANDROID_ICON => Ok(Some(Cow::Borrowed(include_bytes!("../assets/icons/android.svg")))),
      _ => gpui_kit_assets::AllAssets.load(path),
    }
  }

  fn list(&self, path: &str) -> Result<Vec<SharedString>> {
    gpui_kit_assets::AllAssets.list(path)
  }
}
