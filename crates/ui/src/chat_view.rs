//! The AI chat panel on the right of the window.

use crate::{
  i18n::tr,
  theme::{colors, FONT_SIZE, FONT_SIZE_SM},
  workspace::Workspace,
};
use appforge_ai::Provider;
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Textarea,
    select::Select,
    v_flex, ActiveTheme, Disableable as _, FocusableExt as _, Icon, IconName, Selectable as _, Sizable as _,
  },
  prelude::FluentBuilder as _,
  *,
};

/// The width of the chat panel.
pub(crate) const CHAT_WIDTH: f32 = 360.;

impl Workspace {
  /// The button at the right of the title bar that opens and closes the chat.
  pub(crate) fn chat_toggle(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    Button::new("toggle-chat")
      .icon(Icon::new(IconName::Bot))
      .ghost()
      .small()
      .selected(self.chat.open)
      .tooltip(tr(l, "aiAssistant"))
      .on_click(cx.listener(|this, _, window, cx| this.toggle_chat(window, cx)))
  }

  pub(crate) fn render_chat(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let theme = cx.theme().clone();
    let header = h_flex()
      .h_10()
      .px_4()
      .flex_none()
      .items_center()
      .justify_between()
      .child(div().text_size(FONT_SIZE).font_weight(FontWeight::SEMIBOLD).child(tr(l, if self.chat.history_open { "chats" } else { "aiAssistant" })))
      .child(
        h_flex()
          .gap_1()
          .child(
            Button::new("chat-history")
              .icon(Icon::empty().path("icons/messages-square.svg"))
              .ghost()
              .xsmall()
              .selected(self.chat.history_open)
              .tooltip(tr(l, "chatHistory"))
              .on_click(cx.listener(|this, _, window, cx| this.show_history(window, cx))),
          )
          .child(
            Button::new("new-chat")
              .icon(Icon::new(IconName::Plus))
              .ghost()
              .xsmall()
              .disabled(self.chat.messages.is_empty() && !self.chat.history_open)
              .tooltip(tr(l, "newChat"))
              .on_click(cx.listener(|this, _, window, cx| this.new_chat(window, cx))),
          )
          .child(
            Button::new("close-chat")
              .icon(Icon::new(IconName::Close))
              .ghost()
              .xsmall()
              .on_click(cx.listener(|this, _, window, cx| this.toggle_chat(window, cx))),
          ),
      );
    let provider = self.settings.ai.provider;
    let body: AnyElement = if self.chat.history_open {
      self.chat_history_list(cx)
    } else if !self.settings.ai.has_key(provider) {
      v_flex()
        .flex_1()
        .p_4()
        .gap_3()
        .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "addKeyFirst")))
        .child(
          h_flex().child(
            Button::new("chat-open-settings")
              .label(tr(l, "openAiSettings"))
              .outline()
              .on_click(cx.listener(|this, _, _, cx| this.open_ai_settings(cx))),
          ),
        )
        .into_any_element()
    } else if self.chat.messages.is_empty() {
      div().flex_1().p_4().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "askAnything")).into_any_element()
    } else {
      let bubbles = self.chat.messages.iter().enumerate().map(|(index, message)| {
        let bubble = div().max_w_full().px_3().py_2().rounded_lg().text_size(FONT_SIZE).child(message.text.clone());
        let bubble = if message.from_user { bubble.bg(theme.primary).text_color(theme.primary_foreground) } else { bubble.bg(c.hover) };
        let row = h_flex().w_full().when(message.from_user, |row| row.justify_end()).child(bubble);
        let edits = message.edits.iter().enumerate().map(|(position, edit)| {
          use crate::chat_edits::EditField;
          let field = tr(
            l,
            match edit.field {
              EditField::Name => "appName",
              EditField::Short => "shortDescription",
              EditField::Description => "fullDescription",
            },
          );
          let stores = match (edit.ios, edit.android) {
            (true, true) => "iOS, Android",
            (true, false) => "iOS",
            _ => "Android",
          };
          let value: String = edit.value.chars().take(240).collect();
          v_flex()
            .w_full()
            .gap_1p5()
            .p_2()
            .rounded_lg()
            .border_1()
            .border_color(c.border)
            .bg(theme.background)
            .child(div().text_size(FONT_SIZE_SM).font_weight(FontWeight::MEDIUM).text_color(c.text_secondary).child(format!("{stores} · {field}")))
            .child(div().text_size(FONT_SIZE).child(if edit.value.chars().count() > 240 { format!("{value}…") } else { value }))
            .child(
              h_flex().child(
                Button::new(SharedString::from(format!("apply-edit-{index}-{position}")))
                  .icon(Icon::new(IconName::Check))
                  .label(tr(l, if edit.applied { "chatApplied" } else { "chatApply" }))
                  .outline()
                  .small()
                  .disabled(edit.applied)
                  .on_click(cx.listener(move |this, _, window, cx| this.apply_chat_edit(index, position, window, cx))),
              ),
            )
        });
        v_flex().w_full().gap_2().child(row).children(edits)
      });
      v_flex()
        .id("chat-messages")
        .flex_1()
        .min_h_0()
        .p_3()
        .gap_2()
        .overflow_y_scroll()
        .track_scroll(&self.chat.scroll)
        .children(bubbles)
        .children(self.chat.busy.then(|| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "thinking"))))
        .into_any_element()
    };
    let model_select = match provider {
      Provider::OpenAi => &self.ai_form.openai_model,
      Provider::Anthropic => &self.ai_form.anthropic_model,
    };
    // A rounded box like a modern chat composer: the message on top, the provider and model menus and Send below.
    let composer = v_flex()
      .w_full()
      .gap_1()
      .p_2()
      .rounded_xl()
      .border_1()
      .border_color(c.border)
      .bg(theme.background)
      .child(Textarea::new(&self.chat.input).appearance(false))
      .child(
        h_flex()
          .gap_1()
          .items_center()
          .child(div().w(rems(6.5)).child(Select::new(&self.ai_form.provider_select).small().appearance(false).focus_ring(false)))
          .child(div().flex_1().min_w_0().child(Select::new(model_select).small().appearance(false).focus_ring(false)))
          .child(
            Button::new("send-chat")
              .icon(Icon::new(IconName::ArrowUp))
              .primary()
              .small()
              .rounded_full()
              .disabled(self.chat.busy || self.chat.input.read(cx).value().trim().is_empty())
              .tooltip(tr(l, "send"))
              .on_click(cx.listener(|this, _, window, cx| this.send_chat(window, cx))),
          ),
      );
    let hint = div().px_1().pt_1().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "chatHint"));
    let footer = v_flex().flex_none().p_3().child(composer).child(hint);
    v_flex().w(px(CHAT_WIDTH)).h_full().flex_none().bg(c.surface).border_l_1().border_color(c.border).child(header).child(body).child(footer)
  }

  /// The saved conversations: a row each (title and date) to open it, and a button to delete it.
  fn chat_history_list(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    if self.chat.history.is_empty() {
      return div().flex_1().p_4().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "noChats")).into_any_element();
    }
    let rows: Vec<AnyElement> = self
      .chat
      .history
      .iter()
      .map(|record| {
        let (open_id, delete_id) = (record.id.clone(), record.id.clone());
        let title: SharedString = if record.title.is_empty() { tr(l, "untitledChat") } else { record.title.clone().into() };
        let current = record.id == self.chat.record.id;
        h_flex()
          .id(SharedString::from(format!("chat-row-{}", record.id)))
          .w_full()
          .gap_2()
          .px_3()
          .py_2()
          .items_center()
          .rounded_md()
          .cursor_pointer()
          .when(current, |row| row.bg(c.selected))
          .hover(move |row| row.bg(c.hover))
          .on_click(cx.listener(move |this, _, _, cx| this.open_chat(&open_id, cx)))
          .child(
            v_flex()
              .flex_1()
              .min_w_0()
              .child(div().truncate().text_size(FONT_SIZE).child(title))
              .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(crate::workspace::chat_time(record.updated))),
          )
          .child(
            Button::new(SharedString::from(format!("delete-chat-{}", record.id)))
              .icon(Icon::new(IconName::Delete))
              .ghost()
              .xsmall()
              .tooltip(tr(l, "deleteChat"))
              .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.delete_chat(&delete_id, window, cx)
              })),
          )
          .into_any_element()
      })
      .collect();
    v_flex().id("chat-history").flex_1().min_h_0().p_2().gap_0p5().overflow_y_scroll().children(rows).into_any_element()
  }
}
