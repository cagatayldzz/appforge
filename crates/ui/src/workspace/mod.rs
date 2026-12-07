//! The window's state: settings, the connections, the categories and every background task.

use crate::i18n::{tr, trf};
mod ai;
mod categories;
mod chat_context;
mod chats;
mod google;
mod history;
mod save_changes;
mod session;
mod settings;
mod store_sync;
mod sync;
mod updates;

/// "2026-12-07 13:45 UTC" for a saved chat.
pub(crate) fn chat_time(seconds: u64) -> String {
  sync::timestamp(seconds)
}

pub use categories::Platform;

pub use appforge_storage::ListingTab;

/// Which categories the home page lists.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HomeFilter {
  #[default]
  All,
  Active,
  Removed,
}

use appforge_ai::Provider;
use appforge_appstore::{Client, Credentials};
use appforge_storage::{AppleAccount, FileSecrets, Keychain, Language, SecretKey, SecretStore, Settings};
use gpui_kit::{
  component::{
    input::{InputEvent, InputState, TextareaState},
    notification::Notification,
    select::{SelectEvent, SelectState},
    IndexPath, WindowExt as _,
  },
  *,
};
use std::{path::PathBuf, sync::Arc, time::Duration};

use crate::forms::{read_area, read_input, set_area, set_input};

/// How long the window must be still before its place is written.
const WINDOW_SAVE_DELAY: Duration = Duration::from_millis(500);

/// The pages of Settings, listed in the left column while Settings is open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingsPage {
  General,
  Connections,
  Ai,
  Sync,
  About,
}

impl SettingsPage {
  pub const ALL: [SettingsPage; 5] = [Self::General, Self::Connections, Self::Ai, Self::Sync, Self::About];

  pub fn label(self) -> &'static str {
    match self {
      Self::General => "general",
      Self::Connections => "connections",
      Self::Ai => "ai",
      Self::Sync => "sync",
      Self::About => "about",
    }
  }
}

pub struct LoginKey {
  pub file_name: String,
  pub pem: String,
}

/// The App Store Connect key being connected.
pub struct LoginForm {
  pub issuer: Entity<InputState>,
  pub key_id: Entity<InputState>,
  pub key: Option<LoginKey>,
  pub busy: bool,
  pub error: Option<SharedString>,
}

/// The Google Play service account being connected: the JSON file chosen, before it is saved.
#[derive(Default)]
pub struct GoogleForm {
  pub key: Option<LoginKey>,
  pub error: Option<SharedString>,
}

/// The AI page of Settings: an API key field and a model menu for each provider.
pub struct AiForm {
  pub openai_key: Entity<InputState>,
  pub anthropic_key: Entity<InputState>,
  /// The provider menu of the chat panel.
  pub provider_select: Entity<SelectState<Vec<SharedString>>>,
  pub openai_model: Entity<SelectState<Vec<SharedString>>>,
  pub anthropic_model: Entity<SelectState<Vec<SharedString>>>,
}

/// One message of the chat panel.
pub struct ChatMessage {
  pub from_user: bool,
  /// What the panel shows: the text without the edit tags.
  pub text: SharedString,
  /// What was sent or received, tags included; it is what the history keeps and the model sees again.
  pub raw: String,
  /// The values the assistant proposes for the listing; each has an Apply button.
  pub edits: Vec<crate::chat_edits::ChatEdit>,
}

impl ChatMessage {
  pub fn new(from_user: bool, raw: &str) -> Self {
    if from_user {
      return Self { from_user, text: raw.to_owned().into(), raw: raw.to_owned(), edits: Vec::new() };
    }
    let (text, edits) = crate::chat_edits::parse_answer(raw);
    Self { from_user, text: text.into(), raw: raw.to_owned(), edits }
  }
}

/// The chat panel on the right of the window.
pub struct Chat {
  pub open: bool,
  pub input: Entity<TextareaState>,
  pub messages: Vec<ChatMessage>,
  /// The conversation being written; it is saved to the history after each message.
  pub record: appforge_storage::ChatRecord,
  pub store: appforge_storage::ChatStore,
  /// The saved conversations, while the history shows.
  pub history: Vec<appforge_storage::ChatRecord>,
  pub history_open: bool,
  pub busy: bool,
  pub scroll: ScrollHandle,
}

/// The fields of the store listing. The text fields of `Listings::ios` are shared by both platforms; each platform has its own app id.
pub struct ListingForm {
  pub name: Entity<InputState>,
  pub short_description: Entity<InputState>,
  pub description: Entity<TextareaState>,
  /// The bundle id or package name the listing is loaded for.
  pub app_id: Entity<InputState>,
}

/// The listing fields of both platforms.
pub struct Listings {
  pub ios: ListingForm,
  pub android: ListingForm,
}

impl Listings {
  pub fn of(&self, platform: Platform) -> &ListingForm {
    match platform {
      Platform::Ios => &self.ios,
      Platform::Android => &self.android,
    }
  }
}

/// The fields of one platform's listing, and the subscriptions that redraw the screen as they change (the counters).
fn new_listing_form(window: &mut Window, cx: &mut Context<Workspace>) -> (ListingForm, Vec<Subscription>) {
  let form = ListingForm {
    name: cx.new(|cx| InputState::new(window, cx)),
    short_description: cx.new(|cx| InputState::new(window, cx)),
    description: cx.new(|cx| TextareaState::new(window, cx).rows(12)),
    app_id: cx.new(|cx| InputState::new(window, cx)),
  };
  let mut subscriptions: Vec<Subscription> =
    [&form.name, &form.short_description].into_iter().map(|field| cx.observe(field, |_, _, cx| cx.notify())).collect();
  subscriptions.push(cx.observe(&form.description, |_, _, cx| cx.notify()));
  (form, subscriptions)
}

/// Tasks live on the workspace; replacing one cancels the previous one.
#[derive(Default)]
pub(crate) struct Tasks {
  pub(crate) sign_in: Option<Task<()>>,
  pub(crate) key_file: Option<Task<()>>,
  pub(crate) google_file: Option<Task<()>>,
  pub(crate) header_file: Option<Task<()>>,
  pub(crate) folder_file: Option<Task<()>>,
  pub(crate) chat: Option<Task<()>>,
  pub(crate) chat_history: Option<Task<()>>,
  pub(crate) history_load: Option<Task<()>>,
  pub(crate) history_save: Option<Task<()>>,
  /// One per platform, so reading one store never cancels the other.
  pub(crate) store: [Option<Task<()>>; 2],
  pub(crate) sync: Option<Task<()>>,
  pub(crate) secrets: Option<Task<()>>,
  pub(crate) window: Option<Task<()>>,
}

pub struct Workspace {
  pub data_dir: PathBuf,
  updates: updates::Updates,
  pub settings: Settings,
  /// The settings file exists but could not be read: nothing is saved over it.
  pub settings_locked: bool,
  pub(crate) secrets: Arc<dyn SecretStore>,
  /// The category open in the main area; none shows the home page with every category.
  pub selected_category: Option<String>,
  /// The edit page of the open category shows instead of a platform.
  pub editing_category: bool,
  /// The tab of the home page.
  pub home_filter: HomeFilter,
  pub category_name: Entity<InputState>,
  /// The listing fields of each platform.
  pub listings: Listings,
  /// Which platforms each field of the listing form shows (see `ListingField`).
  pub field_tabs: [ListingTab; 4],
  /// The explanations of what differs between the stores that are open under their field (`<platform>-<field>`).
  pub open_notes: Vec<SharedString>,
  /// A listing is being read from its store (iOS, Android).
  pub store_loading: [bool; 2],
  /// The version history of the open product, oldest first.
  pub history: Vec<appforge_storage::HistoryEntry>,
  pub history_store: appforge_storage::HistoryStore,
  pub show_settings: bool,
  pub settings_page: SettingsPage,
  pub login: LoginForm,
  pub google: GoogleForm,
  pub ai_form: AiForm,
  /// The repository address field of the Sync page.
  pub sync_url: Entity<InputState>,
  /// A sync is running.
  pub syncing: bool,
  /// The provider whose saved API key is being replaced.
  pub editing_key: Option<Provider>,
  pub chat: Chat,
  /// The language menu of Settings. Add a language to `Language::ALL` and it shows up here.
  pub language_select: Entity<SelectState<Vec<SharedString>>>,
  _subscriptions: Vec<Subscription>,
  pub(crate) tasks: Tasks,
}

/// Release builds keep secrets in the Keychain; development builds use a private file, so the Keychain never asks for its password.
fn secret_store(data_dir: &std::path::Path) -> Arc<dyn SecretStore> {
  if cfg!(debug_assertions) {
    Arc::new(FileSecrets::new(data_dir.join("dev-secrets.json")))
  } else {
    Arc::new(Keychain)
  }
}

impl Workspace {
  pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
    let data_dir = appforge_storage::data_dir();
    let (settings, settings_locked) = match Settings::load(&data_dir.join("settings.json")) {
      Ok(settings) => (settings, false),
      Err(_) => (Settings::default(), true),
    };
    let login = LoginForm {
      issuer: cx.new(|cx| InputState::new(window, cx).placeholder("00000000-0000-0000-0000-000000000000")),
      key_id: cx.new(|cx| InputState::new(window, cx).placeholder("ABC123DEFG")),
      key: None,
      busy: false,
      error: None,
    };
    let (ios_listing, mut listing_subscriptions) = new_listing_form(window, cx);
    let (android_listing, android_subscriptions) = new_listing_form(window, cx);
    listing_subscriptions.extend(android_subscriptions);
    // A bundle id or package name that was typed is read from its store as soon as the field is left or Enter is pressed.
    for (platform, field) in [(Platform::Ios, ios_listing.app_id.clone()), (Platform::Android, android_listing.app_id.clone())] {
      listing_subscriptions.push(cx.subscribe_in(&field, window, move |this, _, event: &InputEvent, window, cx| {
        if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
          this.load_changed_app_id(platform, window, cx);
        }
      }));
    }
    let listings = Listings { ios: ios_listing, android: android_listing };
    let language_names: Vec<SharedString> = Language::ALL.iter().map(|language| SharedString::new_static(language.native_name())).collect();
    let selected_language = Language::ALL.iter().position(|language| *language == settings.language).map(IndexPath::new);
    let language_select = cx.new(|cx| SelectState::new(language_names, selected_language, window, cx));
    let language_subscription = cx.subscribe_in(&language_select, window, |this, _, event: &SelectEvent<Vec<SharedString>>, window, cx| {
      let SelectEvent::Confirm(Some(name)) = event else { return };
      if let Some(language) = Language::ALL.iter().find(|language| language.native_name() == name.as_ref()) {
        this.set_language(*language, window, cx);
      }
    });
    let model_select = |provider: Provider, chosen: &str, window: &mut Window, cx: &mut Context<Self>| {
      let labels: Vec<SharedString> = provider.models().iter().map(|model| SharedString::new_static(model.label)).collect();
      let selected = provider.models().iter().position(|model| model.id == chosen).map(IndexPath::new);
      let select = cx.new(|cx| SelectState::new(labels, selected, window, cx));
      let subscription = cx.subscribe_in(&select, window, move |this, _, event: &SelectEvent<Vec<SharedString>>, window, cx| {
        let SelectEvent::Confirm(Some(label)) = event else { return };
        if let Some(model) = provider.models().iter().find(|model| model.label == label.as_ref()) {
          this.set_model(provider, model.id, window, cx);
        }
      });
      (select, subscription)
    };
    let (openai_model, openai_subscription) = model_select(Provider::OpenAi, settings.ai.model(Provider::OpenAi), window, cx);
    let (anthropic_model, anthropic_subscription) = model_select(Provider::Anthropic, settings.ai.model(Provider::Anthropic), window, cx);
    let provider_names: Vec<SharedString> = Provider::ALL.iter().map(|provider| SharedString::new_static(provider.label())).collect();
    let selected_provider = Provider::ALL.iter().position(|provider| *provider == settings.ai.provider).map(IndexPath::new);
    let provider_select = cx.new(|cx| SelectState::new(provider_names, selected_provider, window, cx));
    let provider_subscription = cx.subscribe_in(&provider_select, window, |this, _, event: &SelectEvent<Vec<SharedString>>, window, cx| {
      let SelectEvent::Confirm(Some(label)) = event else { return };
      if let Some(provider) = Provider::ALL.iter().find(|provider| provider.label() == label.as_ref()) {
        if this.settings.ai.provider != *provider {
          this.set_provider(*provider, window, cx);
        }
      }
    });
    let ai_form = AiForm {
      openai_key: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("sk-…")),
      anthropic_key: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("sk-ant-…")),
      provider_select,
      openai_model,
      anthropic_model,
    };
    let chat_input =
      cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 6).submit_on_enter(true).placeholder(tr(settings.language, "typeMessage")));
    let chat_subscription = cx.subscribe_in(&chat_input, window, |this, _, event: &InputEvent, window, cx| {
      if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
        this.send_chat(window, cx);
      }
    });
    let chat_observer = cx.observe(&chat_input, |_, _, cx| cx.notify());
    let chat = Chat {
      open: false,
      input: chat_input,
      messages: Vec::new(),
      record: appforge_storage::ChatRecord::new(),
      store: Self::chat_store(&data_dir),
      history: Vec::new(),
      history_open: false,
      busy: false,
      scroll: ScrollHandle::new(),
    };
    let secrets = secret_store(&data_dir);
    let field_tabs = settings.listing_tabs;
    let history_store = appforge_storage::HistoryStore::new(&data_dir);
    let mut this = Self {
      data_dir,
      updates: updates::Updates::default(),
      settings,
      settings_locked,
      secrets,
      selected_category: None,
      editing_category: false,
      home_filter: HomeFilter::default(),
      category_name: cx.new(|cx| InputState::new(window, cx)),
      listings,
      field_tabs,
      open_notes: Vec::new(),
      history: Vec::new(),
      history_store,
      store_loading: [false; 2],
      show_settings: false,
      settings_page: SettingsPage::General,
      login,
      google: GoogleForm::default(),
      ai_form,
      sync_url: cx.new(|cx| InputState::new(window, cx).placeholder("git@github.com:you/appforge-data.git")),
      syncing: false,
      editing_key: None,
      chat,
      language_select,
      _subscriptions: std::iter::once(language_subscription)
        .chain([
          cx.observe_window_appearance(window, |this, window, cx| crate::theme::apply_theme(this.settings.theme, window, cx)),
          cx.observe_window_bounds(window, |this, window, cx| this.remember_window(window, cx)),
          // Quitting right after a resize must not lose the new size: write it now instead of after the delay.
          cx.on_app_quit(|this, _| {
            this.save_window_now();
            async {}
          }),
        ])
        .chain([chat_observer, provider_subscription, openai_subscription, anthropic_subscription, chat_subscription])
        .chain(listing_subscriptions)
        .collect(),
      tasks: Tasks::default(),
    };
    if this.settings_locked {
      this.login.error = Some(
        "The settings file could not be read, so nothing will be saved. Fix or remove settings.json in the data folder and restart AppForge.".into(),
      );
    }
    crate::theme::apply_theme(this.settings.theme, window, cx);
    if !this.settings.skip_update_check_on_launch {
      this.check_updates(false, window, cx);
    }
    this
  }

  pub(crate) fn error(window: &mut Window, cx: &mut App, message: impl Into<SharedString>) {
    window.push_notification(Notification::error(message), cx);
  }
  pub(crate) fn success(window: &mut Window, cx: &mut App, message: impl Into<SharedString>) {
    window.push_notification(Notification::success(message), cx);
  }
}
