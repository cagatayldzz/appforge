//! Loading the listing an app already has in its store, so the fields do not have to be typed again.

use super::*;
use appforge_appstore::{PlayClient, StoreText};

impl Workspace {
  /// Reads the listing of the app named in the "bundle id / package name" field from its store and fills the fields.
  pub fn load_from_store(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let app_id = read_input(&self.listings.of(platform).app_id, cx);
    if app_id.is_empty() {
      Self::error(window, cx, tr(l, "enterTheAppId"));
      return;
    }
    if self.store_loading[platform.index()] {
      return;
    }
    let category_id = self.selected_category.clone();
    let apple = self.settings.apple.clone();
    if platform == Platform::Ios && apple.is_none() || platform == Platform::Android && self.settings.google.is_none() {
      Self::error(window, cx, tr(l, if platform == Platform::Ios { "connectIosFirst" } else { "connectAndroidFirst" }));
      return;
    }
    let secrets = self.secrets.clone();
    self.store_loading[platform.index()] = true;
    let requested = app_id.clone();
    self.tasks.store = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx
        .background_spawn(async move {
          let missing = |name: &str| format!("The {name} key is missing from the Keychain. Connect again in Settings.");
          match platform {
            Platform::Ios => {
              let account = apple.ok_or_else(|| missing("App Store Connect"))?;
              let private_key =
                secrets.get(SecretKey::ApplePrivateKey).map_err(|error| error.to_string())?.ok_or_else(|| missing("App Store Connect"))?;
              Client::new(Credentials { issuer_id: account.issuer_id, key_id: account.key_id, private_key })
                .listing_by_bundle_id(&app_id)
                .map_err(|error| error.to_string())
            }
            Platform::Android => {
              let json = secrets.get(SecretKey::GoogleServiceAccount).map_err(|error| error.to_string())?.ok_or_else(|| missing("Google Play"))?;
              PlayClient::default().listing(&json, &app_id).map_err(|error| error.to_string())
            }
          }
        })
        .await;
      this
        .update_in(cx, |this, window, cx| {
          this.store_loading[platform.index()] = false;
          match result {
            Ok(text) if this.selected_category == category_id => this.apply_store_text(platform, &requested, text, window, cx),
            Ok(_) => {}
            Err(error) => Self::error(window, cx, error),
          }
          cx.notify();
        })
        .ok();
    }));
    cx.notify();
  }

  fn apply_store_text(&mut self, platform: Platform, app_id: &str, text: StoreText, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let app_id = app_id.to_owned();
    let locale = text.locale.clone();
    self.update_listing(platform, window, cx, |listing| {
      listing.app_id = app_id;
      listing.name = text.name;
      listing.short_description = text.short_description;
      listing.description = text.description;
    });
    self.fill_listing(window, cx);
    Self::success(window, cx, trf(l, "listingLoaded", &[&locale]));
  }
}
