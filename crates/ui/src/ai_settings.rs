//! The AI page of Settings: for each provider, its model and API key, and which one the chat uses.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE_SM},
  widgets::card,
  workspace::Workspace,
};
use appforge_ai::Provider;
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Input,
    select::Select,
    tag::Tag,
    v_flex, Disableable as _,
  },
  *,
};

impl Workspace {
  pub(crate) fn ai_body(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let [first, second] = Provider::ALL.map(|provider| self.provider_card(provider, cx).into_any_element());
    v_flex()
      .gap_4()
      .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "aiKeysStay")))
      .child(first)
      .child(second)
      .into_any_element()
  }

  fn provider_card(&mut self, provider: Provider, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let in_use = self.settings.ai.provider == provider;
    let has_key = self.settings.ai.has_key(provider);
    let (key_input, model_select) = match provider {
      Provider::OpenAi => (&self.ai_form.openai_key, &self.ai_form.openai_model),
      Provider::Anthropic => (&self.ai_form.anthropic_key, &self.ai_form.anthropic_model),
    };
    let price = provider.model_info(self.settings.ai.model(provider)).map(|info| trf(l, "pricePerMillion", &[&info.price_text()]));
    let action: AnyElement = if in_use {
      Tag::success().child(tr(l, "inUse")).into_any_element()
    } else {
      Button::new(SharedString::from(format!("use-{}", provider.label())))
        .label(trf(l, "useProvider", &[provider.label()]))
        .outline()
        .on_click(cx.listener(move |this, _, window, cx| this.set_provider(provider, window, cx)))
        .into_any_element()
    };
    let label = |text: SharedString| div().text_size(FONT_SIZE_SM).font_weight(FontWeight::MEDIUM).text_color(c.text_secondary).child(text);
    let key_row = h_flex()
      .gap_2()
      .items_center()
      .child(div().flex_1().min_w_0().child(Input::new(key_input).mask_toggle()))
      .child(
        Button::new(SharedString::from(format!("save-key-{}", provider.label())))
          .label(tr(l, "save"))
          .primary()
          .on_click(cx.listener(move |this, _, window, cx| this.save_key(provider, window, cx))),
      )
      .children(has_key.then(|| {
        Button::new(SharedString::from(format!("remove-key-{}", provider.label())))
          .label(tr(l, "remove"))
          .outline()
          .disabled(false)
          .on_click(cx.listener(move |this, _, window, cx| this.remove_key(provider, window, cx)))
      }));
    let status = tr(l, if has_key { "aiKeySaved" } else { "aiKeyMissing" });
    let body = v_flex()
      .gap_3()
      .child(
        v_flex()
          .gap_1p5()
          .child(label(tr(l, "model")))
          .child(Select::new(model_select))
          .children(price.map(|price| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(price))),
      )
      .child(
        v_flex()
          .gap_1p5()
          .child(label(tr(l, "apiKey")))
          .child(key_row)
          .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(status)),
      );
    card(provider.label(), None, Some(action), body, &c)
  }
}
