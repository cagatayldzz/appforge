//! Loading the listing an app already has in its store, so the fields do not have to be typed again.

use super::*;
use appforge_appstore::{PlayClient, StoreText};
use gpui_kit::component::{
  button::{Button, ButtonVariants as _},
  h_flex,
};

impl Workspace {
  /// Reads the listing from the store when the id in the field is new (typed, not yet loaded), so no button has to be pressed.
  pub fn load_changed_app_id(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    let typed = read_input(&self.listings.of(platform).app_id, cx);
    let loaded = self.listing_of(platform).map(|listing| listing.app_id.clone()).unwrap_or_default();
    if !typed.is_empty() && typed != loaded && !self.store_loading[platform.index()] && self.selected_category.is_some() {
      self.load_from_store(platform, window, cx);
    }
  }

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
    self.tasks.store[platform.index()] = Some(cx.spawn_in(window, async move |this, cx| {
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
            Err(error) => {
              let error = this.with_account(platform, error);
              Self::error(window, cx, error)
            }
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
    let published = appforge_storage::ListingText {
      name: text.name.clone(),
      short_description: text.short_description.clone(),
      description: text.description.clone(),
    };
    let fields = vec![("name", text.name.clone()), ("short", text.short_description.clone()), ("description", text.description.clone())];
    self.record_history(platform, fields, appforge_storage::HistorySource::Loaded, window, cx);
    self.update_listing(platform, window, cx, |listing| {
      listing.published = Some(published);
      listing.app_id = app_id;
      listing.name = text.name;
      listing.short_description = text.short_description;
      listing.description = text.description;
    });
    self.fill_listing(window, cx);
    Self::success(window, cx, trf(l, "listingLoaded", &[&locale]));
  }

  /// Asks before the listing of `platform` is sent to its store: that changes what customers see.
  pub fn confirm_update_store(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    if read_input(&self.listings.of(platform).app_id, cx).is_empty() {
      Self::error(window, cx, tr(l, "enterTheAppId"));
      return;
    }
    let form = self.listings.of(platform);
    let (name, short, description) = (read_input(&form.name, cx), read_input(&form.short_description, cx), read_area(&form.description, cx));
    let (name_limit, description_limit) = (crate::listing_view::NAME_LIMIT, crate::listing_view::DESCRIPTION_LIMIT);
    let short_limit = crate::listing_view::short_description_limit(platform);
    if name.chars().count() > name_limit || short.chars().count() > short_limit || description.chars().count() > description_limit {
      let limits = [name_limit, short_limit, description_limit].map(|limit| limit.to_string());
      Self::error(window, cx, trf(l, "overStoreLimit", &[platform.label(), &limits[0], &limits[1], &limits[2]]));
      return;
    }
    let workspace = cx.entity();
    let (store, effect) = match platform {
      Platform::Ios => ("App Store Connect", tr(l, "updateStoreEffectIos")),
      Platform::Android => ("Google Play", tr(l, "updateStoreEffectAndroid")),
    };
    window.open_dialog(cx, move |dialog, _, _| {
      let workspace = workspace.clone();
      let footer = h_flex()
        .justify_end()
        .gap_2()
        .w_full()
        .child(Button::new("update-store-cancel").label(tr(l, "cancel")).outline().on_click(|_, window, cx| window.close_dialog(cx)))
        .child(Button::new("update-store-confirm").label(tr(l, "updateStore")).primary().on_click(move |_, window, cx| {
          window.close_dialog(cx);
          workspace.update(cx, |this, cx| this.update_store(platform, window, cx));
        }));
      dialog.title(trf(l, "updateStoreTitle", &[store])).child(effect.clone()).footer(footer)
    });
  }

  /// Sends the listing of `platform` to its store, on a background task.
  fn update_store(&mut self, platform: Platform, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    if self.store_loading[platform.index()] {
      return;
    }
    self.commit_listing_fields(platform, window, cx);
    let Some(listing) = self.listing_of(platform).cloned() else { return };
    let text =
      StoreText { locale: String::new(), name: listing.name, short_description: listing.short_description, description: listing.description };
    let sent = text.clone();
    let app_id = listing.app_id;
    let apple = self.settings.apple.clone();
    if platform == Platform::Ios && apple.is_none() || platform == Platform::Android && self.settings.google.is_none() {
      Self::error(window, cx, tr(l, if platform == Platform::Ios { "connectIosFirst" } else { "connectAndroidFirst" }));
      return;
    }
    let secrets = self.secrets.clone();
    self.store_loading[platform.index()] = true;
    self.tasks.store[platform.index()] = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx
        .background_spawn(async move {
          let missing = |name: &str| format!("The {name} key is missing from the Keychain. Connect again in Settings.");
          match platform {
            Platform::Ios => {
              let account = apple.ok_or_else(|| missing("App Store Connect"))?;
              let private_key =
                secrets.get(SecretKey::ApplePrivateKey).map_err(|error| error.to_string())?.ok_or_else(|| missing("App Store Connect"))?;
              Client::new(Credentials { issuer_id: account.issuer_id, key_id: account.key_id, private_key })
                .update_listing_by_bundle_id(&app_id, &text)
                .map(|_| ())
                .map_err(|error| error.to_string())
            }
            Platform::Android => {
              let json = secrets.get(SecretKey::GoogleServiceAccount).map_err(|error| error.to_string())?.ok_or_else(|| missing("Google Play"))?;
              PlayClient::default().update_listing(&json, &app_id, &text).map(|_| ()).map_err(|error| error.to_string())
            }
          }
        })
        .await;
      this
        .update_in(cx, |this, window, cx| {
          this.store_loading[platform.index()] = false;
          match result {
            Ok(()) => {
              let published = appforge_storage::ListingText {
                name: sent.name.clone(),
                short_description: sent.short_description.clone(),
                description: sent.description.clone(),
              };
              let fields = vec![("name", sent.name.clone()), ("short", sent.short_description.clone()), ("description", sent.description.clone())];
              this.record_history(platform, fields, appforge_storage::HistorySource::Sent, window, cx);
              this.update_listing(platform, window, cx, |listing| listing.published = Some(published));
              Self::success(window, cx, trf(l, "storeUpdated", &[platform.label()]))
            }
            Err(error) => {
              let error = this.with_account(platform, error);
              Self::error(window, cx, trf(l, "storeUpdateFailed", &[&error]))
            }
          }
          cx.notify();
        })
        .ok();
    }));
    cx.notify();
  }

  /// A refused Google Play call says which service account to give access to.
  fn with_account(&self, platform: Platform, error: String) -> String {
    match (&self.settings.google, platform) {
      (Some(account), Platform::Android) if error.contains("Users and permissions") => {
        format!("{error} {}", trf(self.settings.language, "serviceAccountIs", &[&account.client_email]))
      }
      _ => error,
    }
  }
}
