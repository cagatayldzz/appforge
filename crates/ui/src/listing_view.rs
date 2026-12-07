//! The store listing screen of a platform: where the existing listing is loaded from, and the fields.

use crate::{
  i18n::tr,
  theme::{colors, FONT_SIZE_SM},
  widgets::{area_field, card, centered_with_width, required, text_field},
  workspace::{Platform, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    scroll::ScrollableElement as _,
    v_flex, Icon, IconName,
  },
  *,
};

/// The most each store allows in the name and the full description.
const NAME_LIMIT: usize = 30;
const DESCRIPTION_LIMIT: usize = 4000;

/// The short description is the subtitle on the App Store (30 characters) and the short description on Google Play (80).
fn short_description_limit(platform: Platform) -> usize {
  match platform {
    Platform::Ios => 30,
    Platform::Android => 80,
  }
}

impl Workspace {
  /// The four fields both stores require, for the platform that shows.
  pub(crate) fn render_listing(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let platform = self.platform;
    let header_image = self.current_listing().and_then(|listing| listing.header_image.clone());
    let image_hint = match platform {
      Platform::Ios => tr(l, "headerImageHintIos"),
      Platform::Android => tr(l, "headerImageHintAndroid"),
    };
    let preview = match &header_image {
      Some(path) => div()
        .w_full()
        .h_40()
        .rounded_md()
        .overflow_hidden()
        .border_1()
        .border_color(c.border)
        .child(img(path.clone()).size_full().object_fit(ObjectFit::Contain))
        .into_any_element(),
      None => div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "noImageChosen")).into_any_element(),
    };
    let image_actions = h_flex()
      .gap_2()
      .child(
        Button::new("choose-header-image")
          .icon(Icon::new(IconName::Plus))
          .label(tr(l, if header_image.is_some() { "chooseAnotherImage" } else { "chooseImage" }))
          .outline()
          .on_click(cx.listener(|this, _, window, cx| this.choose_header_image(window, cx))),
      )
      .children(header_image.is_some().then(|| {
        Button::new("clear-header-image")
          .label(tr(l, "remove"))
          .ghost()
          .on_click(cx.listener(|this, _, window, cx| this.clear_header_image(window, cx)))
      }));
    let image = card(tr(l, "headerImage"), Some(image_hint), None, v_flex().gap_3().child(preview).child(image_actions), &c);
    let (id_label, id_hint) = match platform {
      Platform::Ios => ("bundleId", "bundleIdHint"),
      Platform::Android => ("packageName", "packageNameHint"),
    };
    let load = Button::new("load-from-store")
      .icon(Icon::new(IconName::ArrowDown))
      .label(tr(l, "loadFromStore"))
      .outline()
      .loading(self.store_loading)
      .on_click(cx.listener(|this, _, window, cx| this.load_from_store(window, cx)));
    let connection = card(
      tr(l, "fromTheStore"),
      Some(tr(l, id_hint)),
      Some(load.into_any_element()),
      text_field(tr(l, id_label), &self.listing.app_id, None, cx),
      &c,
    );
    let form = v_flex()
      .w_full()
      .py_6()
      .gap_4()
      .child(connection)
      .child(text_field(required(tr(l, "appName")), &self.listing.name, Some(NAME_LIMIT), cx))
      .child(text_field(required(tr(l, "shortDescription")), &self.listing.short_description, Some(short_description_limit(platform)), cx))
      .child(area_field(required(tr(l, "fullDescription")), &self.listing.description, Some(DESCRIPTION_LIMIT), cx))
      .child(image)
      .child(h_flex().child(
        Button::new("save-listing").label(tr(l, "save")).primary().on_click(cx.listener(|this, _, window, cx| this.save_listing(window, cx))),
      ));
    v_flex().id("listing").flex_1().min_h_0().overflow_y_scrollbar().child(centered_with_width(form, rems(48.)))
  }
}
