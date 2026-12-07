//! The Connections page of Settings: the App Store Connect key for iOS and the Google Play service account for Android.

use crate::{
  i18n::{tr, trf},
  theme::colors,
  widgets::{card, text_field},
  workspace::Workspace,
};
use gpui_kit::{
  component::{
    alert::Alert,
    button::{Button, ButtonVariants as _},
    h_flex, v_flex, ActiveTheme, Disableable as _, Icon, IconName,
  },
  *,
};

const API_KEYS_URL: &str = "https://appstoreconnect.apple.com/access/integrations/api";
const SERVICE_ACCOUNTS_URL: &str = "https://console.cloud.google.com/iam-admin/serviceaccounts";

impl Workspace {
  pub(crate) fn connections_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
    v_flex().gap_4().child(self.ios_connection(cx)).child(self.android_connection(cx)).into_any_element()
  }

  /// The App Store Connect API key: Issuer ID, Key ID and the `.p8` file. The private key goes to the Keychain.
  fn ios_connection(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let muted = cx.theme().muted_foreground;
    let title = tr(l, "iosConnection");
    if let Some(account) = &self.settings.apple {
      let action =
        Button::new("settings-sign-out").label(tr(l, "disconnect")).outline().on_click(cx.listener(|this, _, window, cx| this.sign_out(window, cx)));
      return card(title, Some(trf(l, "signedInWithKey", &[&account.key_id])), Some(action.into_any_element()), div(), &c);
    }
    let (file_label, chosen): (SharedString, bool) = match &self.login.key {
      Some(key) => (key.file_name.clone().into(), true),
      None => (tr(l, "noFileChosen"), false),
    };
    let body = v_flex()
      .gap_3()
      .child(text_field(tr(l, "issuerId"), &self.login.issuer, None, cx))
      .child(text_field(tr(l, "keyId"), &self.login.key_id, None, cx))
      .child(
        h_flex()
          .gap_2()
          .items_center()
          .child(
            Button::new("choose-key")
              .icon(Icon::new(if chosen { IconName::Check } else { IconName::Plus }))
              .label(if chosen { tr(l, "chooseAnotherFile") } else { tr(l, "chooseP8File") })
              .outline()
              .on_click(cx.listener(|this, _, window, cx| this.choose_key_file(window, cx))),
          )
          .child(div().text_sm().text_color(muted).child(file_label)),
      )
      .child(div().text_xs().text_color(muted).child(tr(l, "theFileIsNamed")))
      .children(self.login.error.clone().map(|error| Alert::error("login-error", error)))
      .child(
        h_flex()
          .gap_2()
          .child(
            Button::new("sign-in")
              .label(tr(l, "connect"))
              .primary()
              .loading(self.login.busy)
              .disabled(self.login.busy || self.settings_locked)
              .on_click(cx.listener(|this, _, window, cx| this.sign_in(window, cx))),
          )
          .child(
            Button::new("open-api-keys")
              .icon(Icon::new(IconName::ExternalLink))
              .label(tr(l, "openAppStoreConnect"))
              .ghost()
              .on_click(|_, _, cx| cx.open_url(API_KEYS_URL)),
          ),
      );
    card(title, Some(tr(l, "notConnected")), None, body, &c)
  }

  /// The Google Play service account: its JSON key file, kept in the Keychain.
  fn android_connection(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let muted = cx.theme().muted_foreground;
    let title = tr(l, "androidConnection");
    if let Some(account) = &self.settings.google {
      let action = Button::new("disconnect-google")
        .label(tr(l, "disconnect"))
        .outline()
        .on_click(cx.listener(|this, _, window, cx| this.disconnect_google(window, cx)));
      return card(title, Some(trf(l, "connectedAs", &[&account.client_email])), Some(action.into_any_element()), div(), &c);
    }
    let body = v_flex()
      .gap_3()
      .child(div().text_xs().text_color(muted).child(tr(l, "serviceAccountHint")))
      .children(self.google.error.clone().map(|error| Alert::error("google-error", error)))
      .child(
        h_flex()
          .gap_2()
          .child(
            Button::new("choose-google-file")
              .icon(Icon::new(IconName::Plus))
              .label(tr(l, "chooseServiceAccountFile"))
              .primary()
              .on_click(cx.listener(|this, _, window, cx| this.choose_google_file(window, cx))),
          )
          .child(
            Button::new("open-service-accounts")
              .icon(Icon::new(IconName::ExternalLink))
              .label(tr(l, "openGoogleCloud"))
              .ghost()
              .on_click(|_, _, cx| cx.open_url(SERVICE_ACCOUNTS_URL)),
          ),
      );
    card(title, Some(tr(l, "notConnected")), None, body, &c)
  }
}
