//! Connecting to and disconnecting from Google Play with a service account key (a JSON file).

use super::*;
use appforge_storage::GoogleAccount;

/// The email of the service account in `json`, or why the file is not a service account key.
fn service_account_email(json: &str) -> Result<String, &'static str> {
  let value: serde_json::Value = serde_json::from_str(json).map_err(|_| "notJson")?;
  let text = |name: &str| value.get(name).and_then(|field| field.as_str()).unwrap_or_default();
  if text("type") != "service_account" || text("private_key").is_empty() || text("client_email").is_empty() {
    return Err("notServiceAccount");
  }
  Ok(text("client_email").to_owned())
}

impl Workspace {
  /// Asks for the key file and connects with it as soon as it is valid.
  pub fn choose_google_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
      files: true,
      directories: false,
      multiple: false,
      prompt: Some(tr(self.settings.language, "chooseServiceAccountFile")),
    });
    self.tasks.google_file = Some(cx.spawn_in(window, async move |this, cx| {
      if let Ok(Ok(Some(paths))) = receiver.await {
        if let Some(path) = paths.into_iter().next() {
          this.update_in(cx, |this, window, cx| this.google_file_chosen(path, window, cx)).ok();
        }
      }
    }));
  }

  fn google_file_chosen(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let file_name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
    let json = match std::fs::read_to_string(&path) {
      Ok(json) => json,
      Err(error) => {
        self.google.error = Some(trf(l, "couldNotRead", &[&file_name, &error.to_string()]));
        cx.notify();
        return;
      }
    };
    let client_email = match service_account_email(&json) {
      Ok(email) => email,
      Err(reason) => {
        self.google.error = Some(tr(l, reason));
        cx.notify();
        return;
      }
    };
    self.google.error = None;
    self.settings.google = Some(GoogleAccount { client_email });
    self.save_settings(window, cx);
    let secrets = self.secrets.clone();
    self.tasks.secrets = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx.background_spawn(async move { secrets.set(SecretKey::GoogleServiceAccount, &json) }).await;
      if let Err(error) = result {
        this.update_in(cx, |_, window, cx| Self::error(window, cx, trf(l, "googleKeyNotSaved", &[&error.to_string()]))).ok();
      }
    }));
    cx.notify();
  }

  pub fn disconnect_google(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let secrets = self.secrets.clone();
    self.tasks.secrets = Some(cx.spawn_in(window, async move |this, cx| {
      if let Err(error) = cx.background_spawn(async move { secrets.delete(SecretKey::GoogleServiceAccount) }).await {
        this.update_in(cx, |_, window, cx| Self::error(window, cx, trf(l, "theKeyCouldNot", &[&error.to_string()]))).ok();
      }
    }));
    self.settings.google = None;
    self.google.error = None;
    self.save_settings(window, cx);
    cx.notify();
  }
}
