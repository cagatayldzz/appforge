//! AI: the provider, model and API key chosen in Settings, and the chat panel.

use super::*;
use appforge_ai::Message;

/// The panel talks about the open category when there is one.
const SYSTEM_PROMPT: &str = "You are the assistant inside AppForge, a desktop tool that prepares App Store and Google Play listings. \
Answer briefly and concretely. Respect the store limits: the app name is 30 characters, the App Store subtitle is 30, \
the Google Play short description is 80 and the full description is 4,000.";

impl Workspace {
  pub(super) fn set_model(&mut self, provider: Provider, model: &str, window: &mut Window, cx: &mut Context<Self>) {
    match provider {
      Provider::OpenAi => self.settings.ai.openai_model = model.to_owned(),
      Provider::Anthropic => self.settings.ai.anthropic_model = model.to_owned(),
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  pub fn set_provider(&mut self, provider: Provider, window: &mut Window, cx: &mut Context<Self>) {
    self.settings.ai.provider = provider;
    if let Some(index) = Provider::ALL.iter().position(|candidate| *candidate == provider) {
      self.ai_form.provider_select.update(cx, |select, cx| select.set_selected_index(Some(IndexPath::new(index)), window, cx));
    }
    self.save_settings(window, cx);
    cx.notify();
  }

  fn key_input(&self, provider: Provider) -> &Entity<InputState> {
    match provider {
      Provider::OpenAi => &self.ai_form.openai_key,
      Provider::Anthropic => &self.ai_form.anthropic_key,
    }
  }

  /// Stores the API key typed for `provider` in the Keychain.
  pub fn save_key(&mut self, provider: Provider, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let input = self.key_input(provider).clone();
    let key = read_input(&input, cx);
    if key.is_empty() {
      return;
    }
    set_input(&input, "", window, cx);
    let secrets = self.secrets.clone();
    self.tasks.secrets = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx.background_spawn(async move { secrets.set(SecretKey::ApiKey(provider), &key) }).await;
      this
        .update_in(cx, |this, window, cx| match result {
          Ok(()) => {
            if !this.settings.ai.saved_keys.contains(&provider) {
              this.settings.ai.saved_keys.push(provider);
            }
            this.editing_key = None;
            this.save_settings(window, cx);
            cx.notify();
          }
          Err(error) => Self::error(window, cx, trf(l, "aiKeyNotSaved", &[&error.to_string()])),
        })
        .ok();
    }));
  }

  /// Shows the key field again so the saved key can be replaced.
  pub fn start_key_edit(&mut self, provider: Provider, cx: &mut Context<Self>) {
    self.editing_key = Some(provider);
    cx.notify();
  }

  pub fn cancel_key_edit(&mut self, cx: &mut Context<Self>) {
    self.editing_key = None;
    cx.notify();
  }

  pub fn remove_key(&mut self, provider: Provider, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let secrets = self.secrets.clone();
    self.tasks.secrets = Some(cx.spawn_in(window, async move |this, cx| {
      if let Err(error) = cx.background_spawn(async move { secrets.delete(SecretKey::ApiKey(provider)) }).await {
        this.update_in(cx, |_, window, cx| Self::error(window, cx, trf(l, "theKeyCouldNot", &[&error.to_string()]))).ok();
      }
    }));
    self.settings.ai.saved_keys.retain(|saved| *saved != provider);
    self.save_settings(window, cx);
    cx.notify();
  }

  pub fn toggle_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    self.chat.open = !self.chat.open;
    if self.chat.open {
      let input = self.chat.input.clone();
      window.defer(cx, move |window, cx| input.update(cx, |input, cx| input.focus(window, cx)));
    }
    cx.notify();
  }

  /// Starts a new conversation.
  pub fn clear_chat(&mut self, cx: &mut Context<Self>) {
    self.chat.messages.clear();
    self.chat.busy = false;
    self.tasks.chat = None;
    cx.notify();
  }

  pub fn open_ai_settings(&mut self, cx: &mut Context<Self>) {
    self.show_settings = true;
    self.settings_page = SettingsPage::Ai;
    cx.notify();
  }

  /// What the model is told about the open category.
  fn chat_system_prompt(&self) -> String {
    let Some(category) = self.category() else { return SYSTEM_PROMPT.to_owned() };
    let describe = |platform: Platform, listing: &appforge_storage::StoreListing| {
      format!(
        "{}: name \"{}\"; short description \"{}\"; full description \"{}\".",
        platform.label(),
        listing.name,
        listing.short_description,
        listing.description
      )
    };
    format!(
      "{SYSTEM_PROMPT}\n\nThe user has the product \"{}\" open. Its listings now. {} {}",
      category.name,
      describe(Platform::Ios, &category.ios),
      describe(Platform::Android, &category.android)
    )
  }

  /// Sends what is typed in the chat and adds the answer when it arrives.
  pub fn send_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    let l = self.settings.language;
    let text = read_area(&self.chat.input, cx);
    if text.is_empty() || self.chat.busy {
      return;
    }
    let provider = self.settings.ai.provider;
    if !self.settings.ai.has_key(provider) {
      Self::error(window, cx, tr(l, "addKeyFirst"));
      return;
    }
    set_area(&self.chat.input, "", window, cx);
    self.chat.messages.push(ChatMessage { from_user: true, text: text.into() });
    self.chat.busy = true;
    self.chat.scroll.scroll_to_bottom();
    let model = self.settings.ai.model(provider).to_owned();
    let system = self.chat_system_prompt();
    let history: Vec<Message> =
      self.chat.messages.iter().map(|message| Message { from_user: message.from_user, text: message.text.to_string() }).collect();
    let secrets = self.secrets.clone();
    self.tasks.chat = Some(cx.spawn_in(window, async move |this, cx| {
      let result = cx
        .background_spawn(async move {
          let key = secrets.get(SecretKey::ApiKey(provider)).map_err(|error| error.to_string())?.unwrap_or_default();
          appforge_ai::Client::default().chat(provider, &key, &model, &system, &history).map_err(|error| error.to_string())
        })
        .await;
      this
        .update_in(cx, |this, window, cx| {
          this.chat.busy = false;
          match result {
            Ok(answer) => this.chat.messages.push(ChatMessage { from_user: false, text: answer.into() }),
            Err(error) => Self::error(window, cx, error),
          }
          this.chat.scroll.scroll_to_bottom();
          cx.notify();
        })
        .ok();
    }));
    cx.notify();
  }
}
