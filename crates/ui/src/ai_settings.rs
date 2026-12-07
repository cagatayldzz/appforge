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
    v_flex, Icon, IconName,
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
    let editing = self.editing_key == Some(provider);
    let key_area: AnyElement = if has_key && !editing {
      // A saved key is not shown again: only that it is there, and how to replace or remove it.
      h_flex()
        .w_full()
        .gap_2()
        .items_center()
        .child(Icon::new(IconName::Check).size_4().text_color(c.success))
        .child(div().flex_1().min_w_0().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "aiKeySaved")))
        .child(
          Button::new(SharedString::from(format!("replace-key-{}", provider.label())))
            .label(tr(l, "replaceKey"))
            .outline()
            .on_click(cx.listener(move |this, _, _, cx| this.start_key_edit(provider, cx))),
        )
        .child(
          Button::new(SharedString::from(format!("remove-key-{}", provider.label())))
            .label(tr(l, "remove"))
            .outline()
            .on_click(cx.listener(move |this, _, window, cx| this.remove_key(provider, window, cx))),
        )
        .into_any_element()
    } else {
      v_flex()
        .gap_1p5()
        .child(
          h_flex()
            .gap_2()
            .items_center()
            .child(div().flex_1().min_w_0().child(Input::new(key_input).mask_toggle()))
            .child(
              Button::new(SharedString::from(format!("save-key-{}", provider.label())))
                .label(tr(l, "save"))
                .primary()
                .on_click(cx.listener(move |this, _, window, cx| this.save_key(provider, window, cx))),
            )
            .children(editing.then(|| {
              Button::new(SharedString::from(format!("cancel-key-{}", provider.label())))
                .label(tr(l, "cancel"))
                .outline()
                .on_click(cx.listener(|this, _, _, cx| this.cancel_key_edit(cx)))
            })),
        )
        .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "aiKeyMissing")))
        .into_any_element()
    };
    let body = v_flex()
      .gap_3()
      .child(
        v_flex()
          .gap_1p5()
          .child(label(tr(l, "model")))
          .child(Select::new(model_select))
          .children(price.map(|price| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(price))),
      )
      .child(v_flex().gap_1p5().child(label(tr(l, "apiKey"))).child(key_area));
    card(provider.label(), None, Some(action), body, &c)
  }
}
