//! Connecting to and disconnecting from App Store Connect: the key file, the IDs and the check that Apple accepts them.

use super::*;

impl Workspace {
  pub fn choose_key_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let receiver = cx.prompt_for_paths(PathPromptOptions {
      files: true,
      directories: false,
      multiple: false,
      prompt: Some(tr(self.settings.language, "chooseKey")),
    });
    self.tasks.key_file = Some(cx.spawn_in(window, async move |this, cx| {
      if let Ok(Ok(Some(paths))) = receiver.await {
        if let Some(path) = paths.into_iter().next() {
          this.update_in(cx, |this, window, cx| this.key_file_chosen(path, window, cx)).ok();
        }
      }
    }));
  }

  fn key_file_chosen(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
    let file_name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
    let pem = match std::fs::read_to_string(&path) {
      Ok(pem) => pem,
      Err(error) => {
        self.login.error = Some(trf(self.settings.language, "couldNotRead", &[&file_name, &error.to_string()]));
        cx.notify();
        return;
      }
    };
    if let Err(error) = appforge_appstore::validate_private_key(&pem) {
      self.login.error = Some(error.to_string().into());
      Self::error(window, cx, error.to_string());
      cx.notify();
      return;
    }
    // Apple names the file AuthKey_<KEY ID>.p8, so the Key ID can be filled in.
    if read_input(&self.login.key_id, cx).is_empty() {
      if let Some(key_id) = file_name.strip_prefix("AuthKey_").and_then(|rest| rest.strip_suffix(".p8")) {
        set_input(&self.login.key_id, key_id, window, cx);
      }
    }
    self.login.key = Some(LoginKey { file_name, pem });
    self.login.error = None;
    cx.notify();
  }

  /// Checks the key with Apple and, when it is accepted, keeps the IDs in the settings and the private key in the Keychain.
  pub fn sign_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    if self.login.busy || self.settings_locked {
      return;
    }
    let issuer_id = read_input(&self.login.issuer, cx);
    let key_id = read_input(&self.login.key_id, cx);
    let l = self.settings.language;
    let missing = if issuer_id.is_empty() {
      Some(tr(l, "enterYourIssuerId"))
    } else if key_id.is_empty() {
      Some(tr(l, "enterYourKeyId"))
    } else if self.login.key.is_none() {
      Some(tr(l, "chooseYourP8Private"))
    } else {
      None
    };
    if let Some(message) = missing {
      self.login.error = Some(message);
      cx.notify();
      return;
    }
    let pem = self.login.key.as_ref().map(|key| key.pem.clone()).unwrap_or_default();
    let credentials = Credentials { issuer_id: issuer_id.clone(), key_id: key_id.clone(), private_key: pem.clone() };
    self.login.busy = true;
    self.login.error = None;
    self.tasks.sign_in = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx.background_spawn(async move { Client::new(credentials).verify() }).await;
      this
        .update_in(cx, |this, window, cx| {
          this.login.busy = false;
          match result {
            Ok(()) => this.signed_in(AppleAccount { issuer_id, key_id }, pem, window, cx),
            Err(error) => {
              this.login.error = Some(error.to_string().into());
              Self::error(window, cx, error.to_string());
            }
          }
          cx.notify();
        })
        .ok();
    }));
    cx.notify();
  }

  fn signed_in(&mut self, account: AppleAccount, pem: String, window: &mut Window, cx: &mut Context<Self>) {
    self.settings.apple = Some(account);
    self.save_settings(window, cx);
    let l = self.settings.language;
    let secrets = self.secrets.clone();
    self.tasks.secrets = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx.background_spawn(async move { secrets.set(SecretKey::ApplePrivateKey, &pem) }).await;
      if let Err(error) = result {
        this.update_in(cx, |_, window, cx| Self::error(window, cx, trf(l, "signedInButThe", &[&error.to_string()]))).ok();
      }
    }));
    self.login.key = None;
  }

  pub fn sign_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let secrets = self.secrets.clone();
    self.tasks.secrets = Some(cx.spawn_in(window, async move |this, cx| {
      if let Err(error) = cx.background_spawn(async move { secrets.delete(SecretKey::ApplePrivateKey) }).await {
        this.update_in(cx, |_, window, cx| Self::error(window, cx, trf(l, "theKeyCouldNot", &[&error.to_string()]))).ok();
      }
    }));
    self.settings.apple = None;
    self.save_settings(window, cx);
    cx.notify();
  }
}
