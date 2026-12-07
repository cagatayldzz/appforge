//! The AI chat panel on the right of the window.

use crate::{
  i18n::tr,
  theme::{colors, FONT_SIZE, FONT_SIZE_SM},
  workspace::Workspace,
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Input,
    v_flex, ActiveTheme, Disableable as _, Icon, IconName, Selectable as _, Sizable as _,
  },
  prelude::FluentBuilder as _,
  *,
};

/// The width of the chat panel.
const CHAT_WIDTH: f32 = 360.;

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
      .child(div().text_size(FONT_SIZE).font_weight(FontWeight::SEMIBOLD).child(tr(l, "aiAssistant")))
      .child(
        Button::new("close-chat")
          .icon(Icon::new(IconName::Close))
          .ghost()
          .xsmall()
          .on_click(cx.listener(|this, _, window, cx| this.toggle_chat(window, cx))),
      );
    let provider = self.settings.ai.provider;
    let body: AnyElement = if !self.settings.ai.has_key(provider) {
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
      let bubbles = self.chat.messages.iter().map(|message| {
        let bubble = div().max_w_full().px_3().py_2().rounded_lg().text_size(FONT_SIZE).child(message.text.clone());
        let bubble = if message.from_user { bubble.bg(theme.primary).text_color(theme.primary_foreground) } else { bubble.bg(c.hover) };
        h_flex().w_full().when(message.from_user, |row| row.justify_end()).child(bubble)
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
    let footer = h_flex()
      .flex_none()
      .gap_2()
      .p_3()
      .items_center()
      .border_t_1()
      .border_color(c.border)
      .child(div().flex_1().min_w_0().child(Input::new(&self.chat.input)))
      .child(
        Button::new("send-chat")
          .icon(Icon::new(IconName::ArrowUp))
          .primary()
          .disabled(self.chat.busy)
          .tooltip(tr(l, "send"))
          .on_click(cx.listener(|this, _, window, cx| this.send_chat(window, cx))),
      );
    v_flex().w(px(CHAT_WIDTH)).h_full().flex_none().bg(c.surface).border_l_1().border_color(c.border).child(header).child(body).child(footer)
  }
}
