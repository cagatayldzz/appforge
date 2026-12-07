//! The store listing screen: the listing of each store (all stacked, or one), what differs between them, and the sidebar buttons.

use crate::{
  i18n::{tr, trf},
  theme::{colors, FONT_SIZE_SM},
  widgets::field_with_header,
  workspace::{ListingTab, Platform, Workspace},
};
use gpui_kit::{
  component::{
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, Textarea},
    scroll::ScrollableElement as _,
    tab::{Tab, TabBar},
    v_flex, Icon, IconName, Sizable as _,
  },
  *,
};

/// The most each store allows in the name and the full description.
pub(crate) const NAME_LIMIT: usize = 30;
pub(crate) const DESCRIPTION_LIMIT: usize = 4000;
/// The short description is the subtitle on the App Store (30 characters) and the short description on Google Play (80).
pub(crate) fn short_description_limit(platform: Platform) -> usize {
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
  /// The listing form: tabs (All, iOS, Android), then the listing of each shown store.
  pub(crate) fn render_listing(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let tab = self.listing_tab;
    let tabs = TabBar::new("listing-tabs")
      .segmented()
      .selected_index(match tab {
        ListingTab::All => 0,
        ListingTab::Ios => 1,
        ListingTab::Android => 2,
      })
      .child(Tab::new().label(tr(l, "filterAll")))
      .child(Tab::new().prefix(platform_logo(Platform::Ios).size_4()).label(Platform::Ios.label()))
      .child(Tab::new().prefix(platform_logo(Platform::Android).size_4()).label(Platform::Android.label()))
      .on_click({
        let workspace = cx.entity();
        move |index, _, cx| {
          let tab = [ListingTab::All, ListingTab::Ios, ListingTab::Android][(*index).min(2)];
          workspace.update(cx, |this, cx| {
            this.listing_tab = tab;
            cx.notify();
          });
        }
      });
    let shown: Vec<Platform> = match tab {
      ListingTab::All => vec![Platform::Ios, Platform::Android],
      ListingTab::Ios => vec![Platform::Ios],
      ListingTab::Android => vec![Platform::Android],
    };
    let sections: Vec<AnyElement> = shown.into_iter().map(|platform| self.platform_listing(platform, cx)).collect();
    let body = v_flex().w_full().py_6().gap_6().child(h_flex().child(tabs)).children(sections);
    v_flex().id("listing").flex_1().min_h_0().overflow_y_scrollbar().child(div().w_full().max_w(rems(44.)).px_6().child(body))
  }

  /// A platform's logo in a field label: colored when the field has a value there, muted when it is empty.
  fn filled_mark(platform: Platform, filled: bool, c: &crate::theme::Colors) -> impl IntoElement {
    div().text_color(if filled { c.success } else { c.text_secondary }).child(platform_logo(platform).size_4())
  }

  /// The warning button of a field that differs between the stores; it opens the explanation under the field.
  fn difference_button(&mut self, key: SharedString, exceeded: bool, cx: &mut Context<Self>) -> impl IntoElement {
    let l = self.settings.language;
    let c = colors(cx);
    Button::new(SharedString::from(format!("note-button-{key}")))
      .icon(Icon::empty().path("icons/triangle-alert.svg").text_color(if exceeded { c.danger } else { c.text_secondary }))
      .ghost()
      .xsmall()
      .tooltip(tr(l, "whatDiffers"))
      .on_click(cx.listener(move |this, _, _, cx| this.toggle_note(key.clone(), cx)))
  }

  /// The explanation under a field, when its warning button was clicked.
  fn difference_note(&self, key: &str, text: SharedString, c: &crate::theme::Colors) -> Option<AnyElement> {
    self.open_notes.iter().any(|open| open.as_ref() == key).then(|| {
      div()
        .w_full()
        .p_2()
        .rounded_md()
        .bg(c.surface)
        .border_1()
        .border_color(c.border)
        .text_size(FONT_SIZE_SM)
        .text_color(c.text_secondary)
        .child(text)
        .into_any_element()
    })
  }

  /// The listing of one store: its heading, the three text fields and the header image.
  fn platform_listing(&mut self, platform: Platform, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    let c = colors(cx);
    let label = platform.label();
    let form = self.listings.of(platform);
    let (name, short, description) = (form.name.clone(), form.short_description.clone(), form.description.clone());
    let name_text = name.read(cx).value().to_string();
    let short_text = short.read(cx).value().to_string();
    let description_text = description.read(cx).value().to_string();
    let image = self.listing_of(platform).and_then(|listing| listing.header_image.clone());
    let short_limit = short_description_limit(platform);
    let (short_note, image_note) = match platform {
      Platform::Ios => ("noteShortIos", "headerImageHintIos"),
      Platform::Android => ("noteShortAndroid", "headerImageHintAndroid"),
    };
    let short_key = SharedString::from(format!("{label}-short"));
    let image_key = SharedString::from(format!("{label}-image"));
    let title = |text: SharedString, filled: bool, extra: Option<AnyElement>| {
      h_flex()
        .gap_1p5()
        .items_center()
        .child(Self::filled_mark(platform, filled, &c))
        .child(div().child(text))
        .child(div().text_color(c.danger).child("*"))
        .children(extra)
    };
    let short_button = self.difference_button(short_key.clone(), short_text.chars().count() > short_limit, cx).into_any_element();
    let image_button = self.difference_button(image_key.clone(), false, cx).into_any_element();
    let preview = image.as_ref().map(|path| {
      div()
        .w_full()
        .h_40()
        .rounded_md()
        .overflow_hidden()
        .border_1()
        .border_color(c.border)
        .child(img(path.clone()).size_full().object_fit(ObjectFit::Contain))
        .into_any_element()
    });
    let image_actions = h_flex()
      .gap_2()
      .items_center()
      .child(
        Button::new(SharedString::from(format!("choose-header-image-{label}")))
          .icon(Icon::new(IconName::Plus))
          .label(tr(l, if image.is_some() { "chooseAnotherImage" } else { "chooseImage" }))
          .outline()
          .small()
          .on_click(cx.listener(move |this, _, window, cx| this.choose_header_image(platform, window, cx))),
      )
      .children(image.is_some().then(|| {
        Button::new(SharedString::from(format!("clear-header-image-{label}")))
          .label(tr(l, "remove"))
          .ghost()
          .small()
          .on_click(cx.listener(move |this, _, window, cx| this.clear_header_image(platform, window, cx)))
      }))
      .children(image.is_none().then(|| div().text_size(FONT_SIZE_SM).text_color(c.text_secondary).child(tr(l, "noImageChosen"))));
    let image_title = title(tr(l, "headerImage"), image.is_some(), Some(image_button));
    v_flex()
      .w_full()
      .gap_4()
      .child(
        h_flex()
          .w_full()
          .gap_2()
          .items_center()
          .pb_2()
          .border_b_1()
          .border_color(c.border)
          .child(platform_logo(platform).size_5())
          .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(label)),
      )
      .child(field_with_header(
        title(tr(l, "appName"), !name_text.is_empty(), None),
        name_text.chars().count(),
        Some(NAME_LIMIT),
        Input::new(&name),
        cx,
      ))
      .child(field_with_header(
        title(tr(l, "shortDescription"), !short_text.is_empty(), Some(short_button)),
        short_text.chars().count(),
        Some(short_limit),
        Input::new(&short),
        cx,
      ))
      .children(self.difference_note(&short_key, tr(l, short_note), &c))
      .child(field_with_header(
        title(tr(l, "fullDescription"), !description_text.is_empty(), None),
        description_text.chars().count(),
        Some(DESCRIPTION_LIMIT),
        Textarea::new(&description),
        cx,
      ))
      .child(image_title)
      .children(self.difference_note(&image_key, tr(l, image_note), &c))
      .children(preview)
      .child(image_actions)
      .into_any_element()
  }

  /// The buttons at the bottom of the category sidebar: Save, and one button per store.
  pub(crate) fn listing_buttons(&mut self, cx: &mut Context<Self>) -> AnyElement {
    let l = self.settings.language;
    v_flex()
      .w_full()
      .flex_none()
      .gap_2()
      .p_3()
      .child(
        Button::new("save-listing")
          .label(tr(l, "save"))
          .primary()
          .w_full()
          .on_click(cx.listener(|this, _, window, cx| this.save_listing(window, cx))),
      )
      .children([(Platform::Ios, "App Store"), (Platform::Android, "Google Play")].map(|(platform, store)| {
        Button::new(SharedString::from(format!("update-store-{}", platform.label())))
          .icon(Icon::new(IconName::ArrowUp))
          .label(trf(l, "updateStoreOf", &[store]))
          .outline()
          .w_full()
          .loading(self.store_loading[platform.index()])
          .on_click(cx.listener(move |this, _, window, cx| this.confirm_update_store(platform, window, cx)))
      }))
      .into_any_element()
  }

  /// The blocks that read the listings from the stores: the bundle id or package name, and Load.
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
