//! The store text the apps already have: read from App Store Connect by bundle id.

use crate::{Client, Error};

/// The name and descriptions of one locale of a store listing.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StoreText {
  pub locale: String,
  pub name: String,
  /// The App Store subtitle, or the Google Play short description.
  pub short_description: String,
  pub description: String,
}

impl Client {
  /// The listing of the app with `bundle_id`, in its primary locale (or the first one there is).
  pub fn listing_by_bundle_id(&self, bundle_id: &str) -> Result<StoreText, Error> {
    let bundle_id = bundle_id.trim();
    let app = self
      .apps()?
      .into_iter()
      .find(|app| app.bundle_id == bundle_id)
      .ok_or_else(|| Error::Unexpected(format!("no app with the bundle id {bundle_id} in this App Store Connect account")))?;
    let snapshot = self.snapshot(&app)?;
    let primary = |locale: &str| locale == app.primary_locale;
    let info = snapshot.info_localizations.iter().find(|info| primary(&info.locale)).or(snapshot.info_localizations.first());
    let version = snapshot.version_localizations.iter().find(|version| primary(&version.locale)).or(snapshot.version_localizations.first());
    Ok(StoreText {
      locale: info.map(|info| info.locale.clone()).or_else(|| version.map(|version| version.locale.clone())).unwrap_or_default(),
      name: info.map(|info| info.name.clone()).unwrap_or(app.name),
      short_description: info.map(|info| info.subtitle.clone()).unwrap_or_default(),
      description: version.map(|version| version.description.clone()).unwrap_or_default(),
    })
  }

  /// Writes `text` to the listing of the app with `bundle_id`: the name and subtitle of App Information and the description of
  /// the version in preparation. Apple only accepts edits to a version that is not live, so a live-only app is refused.
  /// Returns whether anything was changed.
  pub fn update_listing_by_bundle_id(&self, bundle_id: &str, text: &StoreText) -> Result<bool, Error> {
    let bundle_id = bundle_id.trim();
    let app = self
      .apps()?
      .into_iter()
      .find(|app| app.bundle_id == bundle_id)
      .ok_or_else(|| Error::Unexpected(format!("no app with the bundle id {bundle_id} in this App Store Connect account")))?;
    let snapshot = self.snapshot(&app)?;
    let primary = |locale: &str| locale == app.primary_locale;
    let version = snapshot.version.as_ref().ok_or_else(|| Error::Unexpected("this app has no version yet".into()))?;
    if !version.is_editable() {
      return Err(Error::Unexpected(format!(
        "version {} is {}: Apple only accepts listing edits on a version in preparation. Create a new version in App Store Connect first.",
        version.version_string, version.state
      )));
    }
    let mut changed = false;
    if let Some(original) = snapshot.info_localizations.iter().find(|info| primary(&info.locale)).or(snapshot.info_localizations.first()) {
      let mut edited = original.clone();
      edited.name = text.name.clone();
      edited.subtitle = text.short_description.clone();
      changed |= self.update_info_localization(&edited, original)?;
    }
    if let Some(original) = snapshot.version_localizations.iter().find(|version| primary(&version.locale)).or(snapshot.version_localizations.first())
    {
      let mut edited = original.clone();
      edited.description = text.description.clone();
      changed |= self.update_version_localization(&edited, original)?;
    }
    Ok(changed)
  }
}
