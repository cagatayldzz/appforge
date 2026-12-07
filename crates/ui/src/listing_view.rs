//! The store listing screen: the listings of iOS and Android side by side, and the sidebar blocks that load them from the stores.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE_SM},
  widgets::{area_field, card, centered_with_width, required, text_field},
  workspace::{Platform, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Input,
    scroll::ScrollableElement as _,
    v_flex, Icon, IconName, Sizable as _,
  },
  *,
};

/// The most each store allows in the name and the full description.
const NAME_LIMIT: usize = 30;
const DESCRIPTION_LIMIT: usize = 4000;
/// The narrowest a platform's column gets before the two columns stack.
const COLUMN_MIN_WIDTH: f32 = 26.;

/// The short description is the subtitle on the App Store (30 characters) and the short description on Google Play (80).
fn short_description_limit(platform: Platform) -> usize {
  match platform {
    Platform::Ios => 30,
    Platform::Android => 80,
  }
}

/// The store logo of a platform.
pub(crate) fn platform_logo(platform: Platform) -> Icon {
  Icon::empty().path(match platform {
    Platform::Ios => crate::APPLE_ICON,
    Platform::Android => crate::ANDROID_ICON,
  })
}

impl Workspace {
  /// The listings of both platforms next to each other (stacked when the window is narrow).
  pub(crate) fn render_listing(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let columns = h_flex()
      .w_full()
      .py_6()
      .gap_8()
      .flex_wrap()
      .items_start()
      .child(self.platform_listing(Platform::Ios, cx))
      .child(self.platform_listing(Platform::Android, cx));
    v_flex().id("listing").flex_1().min_h_0().overflow_y_scrollbar().child(centered_with_width(columns, rems(100.)))
  }

  /// One platform's listing: its name, the four fields both stores require and Save.
  fn platform_listing(&mut self, platform: Platform, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    let label = platform.label();
    let store_name = match platform {
      Platform::Ios => "App Store",
      Platform::Android => "Google Play",
    };
    let header_image = self.listing_of(platform).and_then(|listing| listing.header_image.clone());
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
        Button::new(SharedString::from(format!("choose-header-image-{label}")))
          .icon(Icon::new(IconName::Plus))
          .label(tr(l, if header_image.is_some() { "chooseAnotherImage" } else { "chooseImage" }))
          .outline()
          .on_click(cx.listener(move |this, _, window, cx| this.choose_header_image(platform, window, cx))),
      )
      .children(header_image.is_some().then(|| {
        Button::new(SharedString::from(format!("clear-header-image-{label}")))
          .label(tr(l, "remove"))
          .ghost()
          .on_click(cx.listener(move |this, _, window, cx| this.clear_header_image(platform, window, cx)))
      }));
    let image = card(tr(l, "headerImage"), Some(image_hint), None, v_flex().gap_3().child(preview).child(image_actions), &c);
    let heading = h_flex()
      .gap_2()
      .items_center()
      .pb_2()
      .border_b_1()
      .border_color(c.border)
      .text_color(c.text)
      .child(platform_logo(platform).size_6())
      .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(label));
    let form = self.listings.of(platform);
    v_flex()
      .flex_1()
      .flex_basis(rems(COLUMN_MIN_WIDTH))
      .min_w(rems(COLUMN_MIN_WIDTH))
      .gap_4()
      .child(heading)
      .child(text_field(required(tr(l, "appName")), &form.name, Some(NAME_LIMIT), cx))
      .child(text_field(required(tr(l, "shortDescription")), &form.short_description, Some(short_description_limit(platform)), cx))
      .child(area_field(required(tr(l, "fullDescription")), &form.description, Some(DESCRIPTION_LIMIT), cx))
      .child(image)
      .child(
        h_flex()
          .gap_2()
          .child(
            Button::new(SharedString::from(format!("save-listing-{label}")))
              .label(tr(l, "save"))
              .primary()
              .on_click(cx.listener(move |this, _, window, cx| this.save_listing(platform, window, cx))),
          )
          .child(
            Button::new(SharedString::from(format!("update-store-{label}")))
              .icon(Icon::new(IconName::ArrowUp))
              .label(trf(l, "updateStoreOf", &[store_name]))
              .outline()
              .loading(self.store_loading[platform.index()])
              .on_click(cx.listener(move |this, _, window, cx| this.confirm_update_store(platform, window, cx))),
          ),
      )
  }

  /// The sidebar blocks that read the listings from the stores: the bundle id or package name, and Load.
  pub(crate) fn store_sources(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let blocks = [Platform::Ios, Platform::Android].map(|platform| {
      let (id_label, id_hint) = match platform {
        Platform::Ios => ("bundleId", "bundleIdHint"),
        Platform::Android => ("packageName", "packageNameHint"),
      };
      let label = platform.label();
      v_flex()
        .w_full()
        .gap_1p5()
        .p_2()
        .rounded_lg()
        .border_1()
        .border_color(c.border)
        .child(
          h_flex()
            .gap_2()
            .items_center()
            .text_color(c.text)
            .child(platform_logo(platform).size_4())
            .child(div().font_weight(FontWeight::MEDIUM).child(label)),
        )
        .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, id_label)))
        .child(Input::new(&self.listings.of(platform).app_id).small())
        .child(div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, id_hint)))
        .child(
          Button::new(SharedString::from(format!("load-from-store-{label}")))
            .icon(Icon::new(IconName::ArrowDown))
            .label(tr(l, "loadFromStore"))
            .outline()
            .small()
            .w_full()
            .loading(self.store_loading[platform.index()])
            .on_click(cx.listener(move |this, _, window, cx| this.load_from_store(platform, window, cx))),
        )
    });
    v_flex()
      .w_full()
      .gap_2()
      .pt_3()
      .child(div().px_1().text_size(FONT_SIZE_SM).font_weight(FontWeight::MEDIUM).text_color(c.text_secondary).child(tr(l, "fromTheStore")))
      .children(blocks)
      .into_any_element()
  }
}
